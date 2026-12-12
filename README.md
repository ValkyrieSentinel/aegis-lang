# Aegis Lang (aegis-lang)

A custom experimental programming language and compiler written in Rust, targeting LLVM IR.

## What it does

Takes .aeg source files and produces output.ll (LLVM IR). You can then compile that with clang to a native binary.

## Language features

- Types: u64, u8, *u8 (pointers), void
- Functions: fn name(arg: type) -> type { ... }, called as expressions or as statements (void functions)
- Variables: let x: u64 = 42; with block scoping and shadowing
- Control flow: if / else if / else, while, return (return; in void functions)
- Pointers: &var, *ptr, dereference assignment *ptr = value
- Syscalls: syscall(rax, rdi, rsi, rdx) - direct Linux x86-64 syscalls from the language
- Strings: "hello\n" compiled to global constants, with escapes \n \t \r \0 \\ \"
- Operators, tightest first: unary - * &, then * / %, then + -, then << >>, then < > <= >=, then == !=, then &, then ^, then |
- All binary operators are left-associative, and all arithmetic and comparisons are unsigned
- Comparisons produce 1 or 0, and any non-zero value counts as true in if and while
- Comments: // line comments

Every value is currently carried as a 64-bit integer, so u8 and *u8 are accepted
but behave like u64 for now.

Returning from _start, or reaching its end, exits the process with that value
(0 by default).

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

    cargo run -- test.aeg              # writes output.ll (use -o to choose another path)
    llc -filetype=obj output.ll -o output.o
    clang -nostdlib -static output.o -o test_program
    ./test_program; echo $?

The program defines its own _start, so it is linked without the C runtime.

## Tests

    cargo test

This compiles every program in tests/programs/ok, builds and runs it, and checks
the exit code and output named in its `// expect-exit:` and `// expect-stdout:`
comments. Programs in tests/programs/err must fail with their `// expect-error:`
message. The tests need llc and clang on PATH and an x86-64 Linux host.

## Architecture

- Lexer - tokenizes source into Token stream
- Parser - recursive descent, builds AST (Function, Stmt, Expr)
- CodeGen - walks AST, emits LLVM IR with SSA registers (%t0, %t1, ...)
- Optimizations - Stage 5 optimization pipeline (extensible)

## License

MIT. Part of the ValkyrieSentinel ecosystem.
"""

