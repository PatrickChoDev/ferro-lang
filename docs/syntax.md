# Ferro Language Demonstration

“Small like Lua, concurrent like Erlang, embeddable like Wren.”
Ferro is a minimal systems and scripting language for fast, safe concurrency and deterministic modularity.

⸻

1. Overview

Ferro blends structured concurrency, typed async I/O, and versioned modularity into a single embeddable runtime.
Its design follows three principles:
	1.	Minimality: the core runtime fits inside small hosts (Go/C/Rust).
	2.	Isolation: concurrency is actor-based and data is copy-safe.
	3.	Determinism: imports are versioned, builds are reproducible.

⸻

2. Language Core

2.1 Structs — Plain Data

struct defines immutable or value-type data. It’s safe to copy across actors or threads.

struct Vec2 {
    x: f64
    y: f64
}

fn add(a: Vec2, b: Vec2) -> Vec2 {
    return Vec2(a.x + b.x, a.y + b.y)
}

The compiler can infer parameter types when they are omitted. The following definitions are equivalent:

```
fn greet(name, count: int) {
    print(name)
}

fn greet(name: str, count: int) {
    print(name)
}
```

Inferred parameters behave like an unannotated `auto` binding: the compiler records the slot but marks it as `Unknown` until downstream passes infer the type from usage.

Type annotations remain optional on a per-parameter basis; add them when you want to constrain inference or improve readability.

2.2 Classes — Stateful Logic

class defines heap-allocated reference types used for encapsulating behavior and mutable state.

class Counter {
    var value: int = 0

    fn inc() { value += 1 }
    fn get() -> int { return value }
}

2.3 Actors — Concurrent Execution Units

actor defines isolated concurrent entities that process messages asynchronously.

actor Worker {
    var count: int = 0

    fn run(job: str) -> Future[str] {
        return async {
            count += 1
            return "Worker[" + count.to_str() + "] finished: " + job
        }
    }
}

2.4 Async, Await, and Futures

async { ... } creates a concurrent block returning a Future[T].
await suspends execution until the future resolves.

fn fetch_data(url: str) -> Future[Result[str, str]] {
    return async {
        let res = await std.net.http_get(url)?
        return Ok(res.to_str())
    }
}


⸻

3. Error Handling

Errors are values, not exceptions. Ferro uses Result[T, E] and short-circuit propagation with ?.

fn safe_div(a: int, b: int) -> Result[int, str] {
    if b == 0 { return Err("divide by zero") }
    return Ok(a / b)
}

fn compute() -> Result[int, str] {
    let x = safe_div(10, 2)?   # returns 5
    let y = safe_div(5, 0)?    # returns early Err("divide by zero")
    return Ok(x + y)
}

You can still use try/catch for local recovery:

try {
    let v = compute()?
} catch e {
    print("caught error:", e)
}


⸻

4. Concurrency Example

actor Logger {
    fn log(msg: str) { print("[log]", msg) }
}

actor Worker {
    var id: int
    var log = Logger()

    fn run(job: str) -> Future[str] {
        return async {
            log.log("Worker " + id.to_str() + " processing " + job)
            return "done:" + job
        }
    }
}

fn main() {
    let w1 = Worker(1)
    let w2 = Worker(2)

    let f1 = w1.run("task A")
    let f2 = w2.run("task B")

    let r1 = await f1
    let r2 = await f2

    print("Results:", r1, r2)
}


⸻

5. Modules

Every Ferro file is a module.
Modules can import other modules with optional version pinning.

5.1 Module Definition

module math.vectors v"1.0" {
    struct Vec2 { x: f64, y: f64 }
    fn add(a: Vec2, b: Vec2) -> Vec2 { return Vec2(a.x + b.x, a.y + b.y) }
}

5.2 Import Syntax

import math.vectors v"1.0"
import std.io               # version optional → use latest available

fn main() {
    let v1 = math.vectors.Vec2(1, 2)
    let v2 = math.vectors.Vec2(3, 4)
    print(math.vectors.add(v1, v2))
}

If version is omitted (import std.io), Ferro automatically loads the latest compatible version registered by the host.

⸻

6. FFI and Host Integration

External (host-provided) modules are defined using @ffi fn, a concise replacement for @ffi extern.

module std.io v"1.0" {
    @ffi fn read_file(path: str) -> Future[Result[bytes, str]]
    @ffi fn write_file(path: str, data: bytes) -> Result[unit, str]
}

Host (Go / C) registers these modules

vm := runtime.NewVM()
io := vm.NewModule("std.io", "1.0")
io.FFI("read_file", readFile)
io.FFI("write_file", writeFile)
vm.RegisterModule(io)

Then Ferro can safely await std.io.read_file("input.txt").

⸻

7. Example: Async File Processing

import std.io
import std.time

struct Task { id: int, file: str }

actor Worker {
    fn process(t: Task) -> Future[Result[unit, str]] {
        return async {
            let content = await std.io.read_file(t.file)?
            let upper = content.to_str().upper()
            await std.io.write_file("out_" + t.id.to_str() + ".txt", upper.bytes())
            return Ok(())
        }
    }
}

fn main() {
    let tasks = [
        Task(1, "alpha.txt"),
        Task(2, "bravo.txt"),
        Task(3, "charlie.txt")
    ]

    let workers = [ Worker(), Worker(), Worker() ]
    let futures = [
        workers[0].process(tasks[0]),
        workers[1].process(tasks[1]),
        workers[2].process(tasks[2])
    ]

    for f in futures {
        match await f {
            Ok(_) => print("Processed OK"),
            Err(e) => print("Failed:", e)
        }
    }

    print("All done at:", std.time.now())
}


⸻

8. Cyclic Imports & Re-exports

Cyclic imports are allowed; Ferro resolves them interface-first.

# file: system.logger.ferro
module system.logger v"1.0" {
    import system.manager
    fn log(msg: str) { print("[log]", msg) }
}

# file: system.manager.ferro
module system.manager v"1.0" {
    import system.logger
    actor Manager {
        fn start() {
            system.logger.log("manager running")
        }
    }
}

Re-exporting:

module math v"1.0" {
    import math.vectors v"1.0"
    export fn add = math.vectors.add
}


⸻

9. Optional Entrypoints

9.1 Top-level Script Mode

For small scripts or embedded use, Ferro executes top-level statements directly.

print("Hello from Ferro!")

9.2 Program Mode (main())

For structured applications:

fn main() {
    print("Starting program")
}

If both exist, top-level runs first, then main().

⸻

10. Error Semantics in Actors

Actors isolate errors; they don’t crash others.

actor Unstable {
    fn risky() -> Result[int, str] {
        if rand() % 2 == 0 { return Err("bad luck") }
        return Ok(42)
    }
}

actor Supervisor {
    fn start() {
        let u = Unstable()
        let r = u.risky()
        match r {
            Ok(v) => print("value:", v)
            Err(e) => print("actor failed:", e)
        }
    }
}

Later, supervisor trees (like Erlang) can restart actors if needed.

⸻

11. Embedding Ferro (Go Example)

A small Go application embedding Ferro for build automation (like Bazel with Starlark):

package main

import (
    "fmt"
    "log"
    "ferro.io/runtime"
)

func main() {
    vm := runtime.NewVM()
    build := vm.NewModule("build.sys", "1.0")

    build.FFI("run", func(args runtime.Args) (any, error) {
        cmd := args.String(0)
        fmt.Println("[host] running:", cmd)
        return fmt.Sprintf("ok: %s", cmd), nil
    })

    vm.RegisterModule(build)
    vm.LoadModuleFromFile("build.user", "", "BUILD.ferro")
    if err := vm.RunMain("build.user", ""); err != nil {
        log.Fatal(err)
    }
}

Ferro script: BUILD.ferro

import build.sys

struct Target { name: str, cmd: str }

fn main() {
    let targets = [
        Target("compile", "go build ./core"),
        Target("docs", "go run tools/docgen.go")
    ]

    for t in targets {
        let res = build.sys.run(t.cmd)
        print("[ferro]", t.name, ":", res)
    }
}

Output:

[host] running: go build ./core
[ferro] compile : ok: go build ./core
[host] running: go run tools/docgen.go
[ferro] docs : ok: go run tools/docgen.go


⸻

12. IR Cache & Compilation Flow

Each module is compiled once and cached by (name, version, hash).

main.ferro ─┬─> system.manager
             ├─> system.logger
             └─> std.io (ffi)

Build steps:
	1.	Parse & resolve modules (cyclic-safe).
	2.	Generate IR.
	3.	Cache compiled IR.
	4.	Execute linked program.

This ensures instant startup, deterministic builds, and tiny binaries.

⸻

13. Language Summary Table

Feature	Description
Paradigm	Concurrent, actor-based, embeddable
Typing	Gradual + inferred
Async Model	Typed Future + await + async
Error Handling	Result, Err, Ok, ?, try/catch
Data Model	struct (value) + class (ref) + actor (concurrent)
Modules	Versioned, cyclic-safe, host-resolved
FFI Syntax	@ffi fn (single keyword)
Entry Point	Optional main(); top-level allowed
Embedding	Host registers modules via API
Goal	Minimal runtime (~<300 KB), concurrency-first design


⸻

14. Philosophy Recap

Ferro aims to be:
	•	Deterministic like Go — concurrency without chaos.
	•	Small like Lua — embeddable everywhere.
	•	Safe like Erlang — failure isolation and supervision.
	•	Flexible like Wren — modern syntax and extensibility.

It can serve as:
	•	a configuration and build DSL (Meta-Ferro),
	•	a scripting runtime for games or apps,
	•	a lightweight concurrent programming language.

⸻

15. Closing Summary

Ferro is the missing bridge between scripting and systems.
A tiny language with actors, async I/O, typed errors, versioned modules, and native FFI —
designed to live inside bigger systems and orchestrate them with deterministic concurrency.
