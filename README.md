# Aegis Lang (aegis-lang)

A custom experimental programming language and compiler written in Rust, targeting LLVM IR.

## What it does

Takes .aeg source files and produces output.ll (LLVM IR). You can then compile that with clang to a native binary.

## Language features

- Types: u64, u8, *u8 (pointers), void
- Functions: fn name(arg: type) -> type { ... }
- Variables: let x: u64 = 42;
- Control flow: if/else, while
- Pointers: &var, *ptr, dereference assignment *ptr = value
- Syscalls: syscall(rax, rdi, rsi, rdx) - direct Linux syscalls from the language
- Strings: "hello" compiled to global constants
- Operators: + - * & | ^ << >> > <
- Comments: // line comments

## Example program

    fn add(a: u64, b: u64) -> u64 {
        return a + b;
    }

    fn _start() {
        let x: u64 = 10;
        let y: u64 = 32;
        let z: u64 = add(x, y);
        syscall(60, z, 0, 0);
    }

## Build and Run

    cargo run -- test.aeg
    llc -filetype=obj output.ll -o output.o
    clang output.o -o test_program
    ./test_program

## Architecture

- Lexer - tokenizes source into Token stream
- Parser - recursive descent, builds AST (Function, Stmt, Expr)
- CodeGen - walks AST, emits LLVM IR with SSA registers (%t0, %t1, ...)
- Optimizations - Stage 5 optimization pipeline (extensible)

## License

MIT. Part of the ValkyrieSentinel ecosystem.
"""

