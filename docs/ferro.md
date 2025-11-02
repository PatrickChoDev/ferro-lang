Ferro: the Language

1. Philosophy

Ferro is a tiny, embeddable systems language designed to be fast, deterministic, and concurrent by default — think Lua’s footprint, Wren’s clarity, and Erlang’s safety, but built for modern multi-core and distributed environments.

It is meant for:
	•	Embedding in hosts like Go, C, or Rust (as a scripting layer).
	•	Extending applications with concurrent logic safely.
	•	Compiling small, deterministic programs or DSLs with actor-level parallelism.

Where most scripting languages (Python, JavaScript, Lua) trade determinism for flexibility, Ferro enforces strict modularity, versioned linking, and message-passing concurrency.

⸻

2. Core Concepts

Ferro is organized around three orthogonal building blocks:

Construct	Role	Analogy
struct	Plain, copyable data; immutable or value-semantics.	like Go struct / Rust struct
class	Reference type with methods and internal mutable state.	like Wren or Swift class
actor	Isolated concurrent entity with its own mailbox.	like Erlang process or Rust async task

This triad replaces the “everything is an object” idea with isolation of intent:
	•	struct = what things are (data),
	•	class = how things behave (logic),
	•	actor = how things live (concurrency).

No shared memory. No data races. Everything concurrent is explicit.

⸻

Example
```ferro
struct Task { id: int, data: str }

class Processor {
    fn run(t: Task) -> str {
        return "Task#" + t.id.to_str() + ": " + t.data.upper()
    }
}

actor Worker {
    var proc = Processor()
    fn handle(t: Task) -> Future[str] {
        return async { return proc.run(t) }
    }
}
```

⸻

3. Concurrency Model

Ferro’s concurrency is built around actors, Futures, and async blocks:
	•	Each actor runs independently in a lightweight runtime scheduler.
	•	All inter-actor communication uses message passing (spawn, await).
	•	Potentially blocking operations return Future[T] and are awaited.
	•	Actors can fail without crashing others — errors are local (Result-based).

The runtime behaves like Erlang’s actor VM but compiled small enough to embed inside any host application.

Example
```ferro
actor Manager {
    fn start() {
        let w = Worker()
        let f = w.handle(Task(1, "compile"))
        match await f {
            Ok(v) => print("Success:", v)
            Err(e) => print("Error:", e)
        }
    }
}

```
⸻


4. Async + Future Integration

Asynchronous blocks are part of the core syntax:

```ferro
fn read_async(path: str) -> Future[Result[str, str]] {
    return async {
        let b = await std.io.read_file(path)?
        return Ok(b.to_str())
    }
}

Parameter types can be inferred when omitted, making quick scripting ergonomics closer to dynamic languages:

```
fn greet(name, count: int) {
    print(name, count)
}

fn greet(name: str, count: int) {
    print(name, count)
}
```

Both definitions are valid; add explicit annotations where you need tighter contracts or documentation.

	•	async { ... } creates a future.
	•	await suspends until completion.
	•	Futures can hold typed results (Future[Result[T, E]]).
	•	All async/await semantics are deterministic and type-safe, with no global event loop magic.

⸻

5. Error Handling

Error handling is a core language feature but designed for value semantics, not exceptions.
	•	Ferro uses Result[T,E], Ok(), Err(), ?, try/catch, and throw as sugar over structured propagation.
	•	No stack unwinding or dynamic exceptions — just value-based flow.

Example:

```
fn safe_div(a: int, b: int) -> Result[int, str] {
    if b == 0 { return Err("divide by zero") }
    return Ok(a / b)
}

fn main() {
    let v = safe_div(10, 0)?
}
```

This makes error propagation predictable and embeddable, suitable for constrained runtimes.

⸻

6. Module System

Every Ferro file is a module, version-pinned for deterministic builds:

```ferro
module std.io v"1.0" {
    extern fn read_file(path: str) -> Future[Result[bytes, str]]
    extern fn write_file(path: str, data: bytes) -> Result[unit, str]
}
```

Importing:

```ferro
import std.io v"1.0"
import math.vectors v"0.3"

fn main() {
    let data = await std.io.read_file("input.txt")
}
```

Key properties:
	•	Version-pinning (v"1.0") ensures reproducibility.
	•	Host defines mapping between names and sources.
	•	Cyclic imports are allowed; compiler resolves them via interface-first passes.
	•	Modules can be cached as IR for fast incremental rebuilds.

⸻

7. FFI Model

Ferro’s FFI (foreign function interface) is built into its module system — no separate syntax layer.

FFI modules (like std.io, std.net, std.time) are defined by host code and registered at runtime.

// Go or C host
`ferro_register_module("std.io", "1.0", &std_io_exports);`

FFI functions appear natively in Ferro:

```
@ffi fn read_file(path: str) -> Future[Result[bytes, str]]
```

and the runtime ensures:
	•	Blocking calls return Future.
	•	Errors are represented as Result.
	•	ABI is minimal: strings, ints, bytes, structs.

⸻

8. Entry Model

Ferro supports both top-level script execution and structured entrypoints:
	•	Script mode: top-level statements run immediately (for embedding).
	•	Program mode: fn main() defines the program’s entrypoint.

```ferro
fn main() {
    print("starting app")
    let app = Manager()
    spawn app.start()
}
```

If no main() exists, Ferro executes the file body once — perfect for REPLs, plugins, or config scripts.

⸻

9. Error and VM Job Model
	•	Language-level errors are typed (Result).
	•	Actor-level crashes are local — can be recovered or supervised.
	•	The VM handles uncaught errors as “job failures,” isolating them from the host.

The VM is responsible only for scheduling and isolation, not exception semantics.

Optional: actor supervisors (Erlang-style restart trees) can be implemented on top of this model.

⸻

10. Embedding and Meta-Ferro

Ferro is designed as a host-extensible language, not just a language runtime.
It can be embedded into applications as a DSL — just like Bazel uses Starlark.

Example (Go host)

```go
vm := runtime.NewVM()
mod := vm.NewModule("build.sys", "1.0")

mod.Extern("run_command", func(args runtime.Args) (any, error) {
    cmd := args.String(0)
    fmt.Println("[host] run:", cmd)
    return fmt.Sprintf("ok: %s", cmd), nil
})
vm.RegisterModule(mod)
vm.LoadModuleFromFile("build.user", "1.0", "BUILD.ferro")
vm.RunMain("build.user", "1.0")
```

Ferroro script

```ferro
import build.sys v"1.0"

fn main() {
    build.sys.run_command("go build ./core")
}
```

This makes Ferro a meta-runtime:
	•	Go, Rust, or C apps embed it to define configuration and orchestration.
	•	Host registers native APIs (extern fn).
	•	Ferro code becomes a first-class DSL for automation, game logic, or build orchestration.

⸻

11. Toolchain and Compilation

Tooling ecosystem:

Tool	Purpose
ferroc	Compiler / CLI tool
ferrod	Language server (LSP)
ferrofmt	Formatter & linter
ferropkg	Optional module/package manager (future)

Compilation flow:
	1.	Parse source (module name v"ver").
	2.	Build dependency graph (cyclic-safe).
	3.	Cache IR by (name, version, hash).
	4.	Link and emit:
	•	native binary
	•	bytecode
	•	embedded object (for host VM)

Minimal IR ensures instant startup — suitable for microcontrollers or build systems.

⸻

12. Syntax Snapshot

```ferro
module demo.app v"1.0" {
    import std.io v"1.0"

    struct Task { id: int, data: str }

    actor Worker {
        fn run(t: Task) -> Future[Result[str, str]] {
            return async {
                let content = await std.io.read_file(t.data)?
                return Ok(content.to_str().upper())
            }
        }
    }

    fn main() {
        let w = Worker()
        let res = await w.run(Task(1, "input.txt"))
        match res {
            Ok(v) => print("Done:", v)
            Err(e) => print("Error:", e)
        }
    }
}
```

⸻

13. Identity Summary

Property	Ferro’s Stance
Paradigm	Concurrent, actor-based, modular
Typing	Gradual + inferred
Error Model	Value-based (Result)
Async Model	Structured, typed Future
Concurrency	Actor-based + message passing
Memory	Copy semantics for struct, ref semantics for class
FFI	Built-in via extern
Modules	Versioned, cached, cyclic allowed
Embedding	First-class (C/Go/Rust API)
Entry	Optional main() or top-level script
Runtime	Lightweight VM, deterministic scheduling
Goal	Lua-sized, Wren-clear, Erlang-safe, Rust-fast


⸻

In one sentence:

Ferro is a small, embeddable systems language that unifies structured concurrency, deterministic modules, and typed async I/O — designed to be embedded like Lua, orchestrate like Erlang, and scale like Go, all within a minimal runtime footprint.
