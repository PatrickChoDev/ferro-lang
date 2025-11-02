use std::fmt;

use ferro_ir::types::Type;

#[derive(Clone)]
pub enum Value {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<Value>),
    Future(Box<Value>),
    Struct(String, Vec<Value>),
    Unknown,
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Unit => write!(f, "()"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Int(i) => write!(f, "{i}"),
            Value::Float(v) => write!(f, "{v}"),
            Value::String(s) => write!(f, "\"{s}\""),
            Value::List(values) => write!(f, "{:?}", values),
            Value::Future(inner) => write!(f, "Future({inner:?})"),
            Value::Struct(name, fields) => write!(f, "{name:?}::{fields:?}"),
            Value::Unknown => write!(f, "<unknown>"),
        }
    }
}

#[allow(dead_code)]
pub fn default_value_for(ty: &Type) -> Value {
    match ty {
        Type::Unit => Value::Unit,
        Type::Bool => Value::Bool(false),
        Type::Int => Value::Int(0),
        Type::Float => Value::Float(0.0),
        Type::String => Value::String(String::new()),
        Type::Bytes => Value::List(Vec::new()),
        Type::Struct(name) | Type::Class(name) | Type::Actor(name) => {
            Value::Struct(name.clone(), Vec::new())
        }
        Type::Future(inner) => Value::Future(Box::new(default_value_for(inner))),
        Type::Result(ok, err) => Value::Struct(
            "Result".to_string(),
            vec![default_value_for(ok), default_value_for(err)],
        ),
        Type::Unknown => Value::Unknown,
    }
}
