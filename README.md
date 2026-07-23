# Aegis Lang (aegis-lang)

A custom experimental programming language and compiler written in Rust, targeting LLVM IR.

## Usage
```bash
cargo run -- test.aeg
llc -filetype=obj output.ll -o output.o
clang output.o -o test_program
./test_program
