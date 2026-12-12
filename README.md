# Aegis Lang (aegis-lang)

A custom experimental programming language and compiler written in Rust, targeting LLVM IR.

## What it does

Takes .aeg source files and produces output.ll (LLVM IR). You can then compile that with clang to a native binary.

## Language features

- Types: u64, u8, pointers (*u8, *u64, **u8, ...), void
- Functions: fn name(arg: type) -> type { ... }, called as expressions or as statements (void functions)
- Variables: let x: u64 = 42; with block scoping and shadowing. Without a type, as in let x = 42;, the type comes from the value
- Control flow: if / else if / else, while, return (return; in void functions)
- Pointers: &var, *ptr, dereference assignment *ptr = value, and ptr + n / ptr - n, which move by whole elements as in C
- Casts: value as type, between u8 and u64 (zero-extend or truncate), between u64 and pointers, and between pointer types
- Syscalls: syscall(rax, rdi, rsi, rdx) - direct Linux x86-64 syscalls from the language
- Strings: "hello\n" compiled to global constants, with escapes \n \t \r \0 \\ \"
- Operators, tightest first: unary - * &, then as, then * / %, then + -, then << >>, then < > <= >=, then == !=, then &, then ^, then |
- All binary operators are left-associative, and all arithmetic and comparisons are unsigned
- Comparisons produce 1 or 0, and any non-zero value counts as true in if and while
- Comments: // line comments and /* block comments */ (block comments do not nest)
- Strings stay on one line: a line break inside quotes is an error, use \n instead

## Error messages

Mistakes are reported as an `error:` line, and the compiler exits with code 1.
Lexer and parser errors name the file, line and column (counted in characters
from 1), and show the line with a caret under the spot:

    error: prog.aeg:2:14: expected ';' after statement
      |
    2 |     let x = 1
      |              ^

The lexer reports unknown characters, unterminated strings and block comments,
unknown escapes and integer literals that don't fit in u64. The parser reports
the token it expected and the one it found, or an unexpected end of file.
Type errors are still reported without a position.

## Types

A type checker runs before code generation and rejects programs whose types
don't fit together, with a message such as:

    error: in function '_start': mismatched types in 'let b': expected u8, found u64 (use 'as u8' to convert)

- u8 is a real byte (an LLVM i8): arithmetic on it wraps at 256, and a store
  through a *u8 writes one byte.
- A u8 widens to u64 on its own wherever a u64 is expected, and in arithmetic
  that mixes the two. Going the other way needs an explicit as u8.
- Integer literals take the type their context expects, so b + 1 with b: u8 is
  u8 arithmetic, and a literal that doesn't fit, such as 256 for a u8, is an error.
- Only pointers can be dereferenced. Pointers and integers convert only with as,
  except that syscall takes any of them as its raw 64-bit arguments.
- Comparisons work on two values of the same type (two pointers must point to
  the same type) and give a u64 of 1 or 0.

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
- TypeChecker - checks types, records the type of every expression, and makes implicit widening explicit
- CodeGen - walks the checked AST, emits LLVM IR with SSA registers (%t0, %t1, ...) using each value's own width
- Optimizations - Stage 5 optimization pipeline (extensible)

## License

MIT. Part of the ValkyrieSentinel ecosystem.
"""

