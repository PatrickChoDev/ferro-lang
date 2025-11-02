use std::collections::HashMap;

use ferro_ir::types::Type;
use ferro_parser::ast::{self, ItemKind, ModulePath, Statement, TypeExpr};
use ferro_tools::diagnostics::{Diagnostic, Severity, Span};

#[derive(Debug, Clone)]
pub struct SemanticModule {
    pub name: String,
    pub functions: Vec<FunctionInfo>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: String,
    pub param_types: Vec<Type>,
    pub return_type: Type,
    pub span: Span,
}

pub fn analyze(module: &ast::Module) -> SemanticModule {
    let name = module
        .header
        .as_ref()
        .map(|header| module_path_to_string(&header.path))
        .unwrap_or_else(|| "anonymous".to_string());

    let mut diagnostics = Vec::new();
    let mut functions = Vec::new();
    let mut subs = Substitutions::default();

    for item in &module.items {
        match &item.kind {
            ItemKind::Function(func) => {
                let inferred_params = infer_parameter_types(func, &mut diagnostics);
                let return_type = func
                    .return_type
                    .as_ref()
                    .map_or(Type::Unknown, type_from_expr);

                if return_type == Type::Unknown {
                    diagnostics.push(
                        Diagnostic::new(
                            Severity::Hint,
                            format!(
                                "function `{}` has no explicit return type; code generation will assume unit",
                                func.name.name
                            ),
                        )
                        .with_span(func.span),
                    );
                }

                let mut env: HashMap<String, Type> = inferred_params
                    .iter()
                    .map(|(name, ty)| (name.clone(), ty.clone()))
                    .collect();
                analyze_block(&func.body, &mut env, &mut diagnostics, &mut subs);

                functions.push(FunctionInfo {
                    name: func.name.name.clone(),
                    param_types: inferred_params.iter().map(|(_, ty)| ty.clone()).collect(),
                    return_type,
                    span: func.span,
                });
            }
            ItemKind::Statement(stmt) => {
                diagnostics.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "top-level statement will execute at load time",
                    )
                    .with_span(stmt.span()),
                );
            }
            _ => (),
        }
    }

    SemanticModule {
        name,
        functions,
        diagnostics,
    }
}

fn infer_parameter_types(
    func: &ast::FunctionDecl,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<(String, Type)> {
    func.params
        .iter()
        .map(|param| {
            let ty = param.ty.as_ref().map_or(Type::Unknown, type_from_expr);
            if ty == Type::Unknown {
                diagnostics.push(
                    Diagnostic::new(
                        Severity::Hint,
                        format!(
                            "parameter `{}` has no explicit type; inference may resolve it later",
                            param.name.name
                        ),
                    )
                    .with_span(param.span),
                );
            }
            (param.name.name.clone(), ty)
        })
        .collect()
}

fn analyze_block(
    block: &ast::Block,
    env: &mut HashMap<String, Type>,
    diagnostics: &mut Vec<Diagnostic>,
    subs: &mut Substitutions,
) {
    let mut scope = env.clone();
    for statement in &block.statements {
        analyze_statement(statement, &mut scope, diagnostics, subs);
    }
}

fn analyze_statement(
    statement: &Statement,
    env: &mut HashMap<String, Type>,
    diagnostics: &mut Vec<Diagnostic>,
    subs: &mut Substitutions,
) {
    use ast::Statement::*;
    match statement {
        Let(stmt) => {
            let value_type = analyze_expression(&stmt.value, env, diagnostics, subs);
            match &stmt.pattern {
                ast::Pattern::Identifier(ident) => {
                    env.insert(ident.name.clone(), value_type);
                }
                ast::Pattern::Wildcard(_) => {}
                ast::Pattern::Literal(lit) => diagnostics.push(
                    Diagnostic::new(Severity::Error, "cannot bind literal pattern in let")
                        .with_span(lit.span()),
                ),
            }
        }
        Return(ret) => {
            if let Some(value_expr) = &ret.value {
                let _ = analyze_expression(value_expr, env, diagnostics, subs);
            }
        }
        For(stmt) => {
            let iterable_type = analyze_expression(&stmt.iterable, env, diagnostics, subs);
            let mut loop_env = env.clone();
            match &stmt.pattern {
                ast::Pattern::Identifier(ident) => {
                    loop_env.insert(ident.name.clone(), iterable_element_type(iterable_type));
                }
                ast::Pattern::Wildcard(_) => {}
                ast::Pattern::Literal(lit) => diagnostics.push(
                    Diagnostic::new(
                        Severity::Error,
                        "literal patterns not allowed in `for` bindings",
                    )
                    .with_span(lit.span()),
                ),
            }
            analyze_block(&stmt.body, &mut loop_env, diagnostics, subs);
        }
        Match(stmt) => {
            let scrutinee_type = analyze_expression(&stmt.scrutinee, env, diagnostics, subs);
            for arm in &stmt.arms {
                subs.unify(scrutinee_type.clone(), pattern_type(&arm.pattern));
                match &arm.body {
                    ast::MatchArmBody::Block(block) => {
                        let mut arm_env = env.clone();
                        analyze_block(block, &mut arm_env, diagnostics, subs);
                    }
                    ast::MatchArmBody::Expression(expr) => {
                        let _ = analyze_expression(expr, env, diagnostics, subs);
                    }
                }
            }
        }
        Spawn(stmt) => {
            let task_type = analyze_expression(&stmt.task, env, diagnostics, subs);
            if !matches!(task_type, Type::Future(_)) {
                diagnostics.push(
                    Diagnostic::new(Severity::Warning, "`spawn` expects a Future expression")
                        .with_span(stmt.span),
                );
            }
        }
        Try(stmt) => {
            let mut try_env = env.clone();
            analyze_block(&stmt.body, &mut try_env, diagnostics, subs);
            let mut catch_env = env.clone();
            analyze_block(&stmt.handler, &mut catch_env, diagnostics, subs);
        }
        Block(block) => {
            let mut inner_env = env.clone();
            analyze_block(block, &mut inner_env, diagnostics, subs);
        }
        Expression(expr) => {
            let _ = analyze_expression(expr, env, diagnostics, subs);
        }
    }
}

fn analyze_expression(
    expr: &ast::Expression,
    env: &HashMap<String, Type>,
    diagnostics: &mut Vec<Diagnostic>,
    subs: &mut Substitutions,
) -> Type {
    use ast::ExpressionKind::*;
    match &expr.kind {
        Literal(lit) => literal_type(lit),
        Path(path) => env
            .get(&module_path_to_string(path))
            .cloned()
            .unwrap_or(Type::Unknown),
        Call { callee, arguments } => {
            let callee_type = analyze_expression(callee, env, diagnostics, subs);
            for arg in arguments {
                let arg_type = analyze_expression(arg, env, diagnostics, subs);
                subs.observe(arg_type);
            }
            callee_type
        }
        Member { receiver, .. } => analyze_expression(receiver, env, diagnostics, subs),
        Index { target, index } => {
            let container = analyze_expression(target, env, diagnostics, subs);
            let _ = analyze_expression(index, env, diagnostics, subs);
            iterable_element_type(container)
        }
        Unary { operand, .. } => analyze_expression(operand, env, diagnostics, subs),
        Binary { left, right, .. } => {
            let left_ty = analyze_expression(left, env, diagnostics, subs);
            let right_ty = analyze_expression(right, env, diagnostics, subs);
            subs.unify(left_ty.clone(), right_ty);
            left_ty
        }
        Assignment { target, value, .. } => {
            let target_ty = analyze_expression(target, env, diagnostics, subs);
            let value_ty = analyze_expression(value, env, diagnostics, subs);
            subs.unify(target_ty.clone(), value_ty);
            target_ty
        }
        Await(inner) => match analyze_expression(inner, env, diagnostics, subs) {
            Type::Future(inner) => *inner,
            other => {
                diagnostics.push(
                    Diagnostic::new(Severity::Warning, "`await` expects a Future")
                        .with_span(expr.span),
                );
                other
            }
        },
        Async(block) => {
            let mut async_env = env.clone();
            analyze_block(block, &mut async_env, diagnostics, subs);
            Type::Future(Box::new(Type::Unknown))
        }
        List(elements) => {
            for element in elements {
                let _ = analyze_expression(element, env, diagnostics, subs);
            }
            Type::Struct("std.list".to_string())
        }
    }
}

fn literal_type(lit: &ast::Literal) -> Type {
    match lit {
        ast::Literal::Integer(_, _) => Type::Int,
        ast::Literal::Float(_, _) => Type::Float,
        ast::Literal::String(_, _) => Type::String,
        ast::Literal::Boolean(_, _) => Type::Bool,
    }
}

fn iterable_element_type(container: Type) -> Type {
    match container {
        Type::Future(inner) => *inner,
        Type::Struct(ref name) if name == "std.list" => Type::Unknown,
        other => other,
    }
}

fn pattern_type(pattern: &ast::Pattern) -> Type {
    match pattern {
        ast::Pattern::Wildcard(_) => Type::Unknown,
        ast::Pattern::Identifier(_) => Type::Unknown,
        ast::Pattern::Literal(lit) => literal_type(lit),
    }
}

fn module_path_to_string(path: &ModulePath) -> String {
    path.segments
        .iter()
        .map(|ident| ident.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

fn type_from_expr(expr: &TypeExpr) -> Type {
    let head = expr
        .path
        .segments
        .first()
        .map(|ident| ident.name.to_lowercase())
        .unwrap_or_default();

    match head.as_str() {
        "unit" => Type::Unit,
        "bool" => Type::Bool,
        "int" => Type::Int,
        "float" => Type::Float,
        "str" | "string" => Type::String,
        "bytes" => Type::Bytes,
        "future" => expr
            .generics
            .get(0)
            .map(type_from_expr)
            .map(|inner| Type::Future(Box::new(inner)))
            .unwrap_or(Type::Future(Box::new(Type::Unknown))),
        "result" => {
            let ok = expr
                .generics
                .get(0)
                .map(type_from_expr)
                .map(Box::new)
                .unwrap_or_else(|| Box::new(Type::Unknown));
            let err = expr
                .generics
                .get(1)
                .map(type_from_expr)
                .map(Box::new)
                .unwrap_or_else(|| Box::new(Type::Unknown));
            Type::Result(ok, err)
        }
        _ => {
            let full = module_path_to_string(&expr.path);
            Type::Struct(full)
        }
    }
}

#[derive(Default)]
struct Substitutions {
    observations: Vec<Type>,
}

impl Substitutions {
    fn observe(&mut self, ty: Type) {
        self.observations.push(ty);
    }

    fn unify(&mut self, _lhs: Type, _rhs: Type) {
        // Placeholder for future unification logic.
    }
}
