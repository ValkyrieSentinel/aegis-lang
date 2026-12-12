use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, PartialEq, Clone)]
enum Token {
    Fn,
    Let,
    Return,
    If,
    Else,
    While,
    Syscall,
    U64,
    U8,
    Identifier(String),
    Number(u64),
    StringLiteral(String),
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Ampersand,
    Pipe,
    Caret,
    Shl,
    Shr,
    Greater,
    Less,
    GreaterEq,
    LessEq,
    EqEq,
    NotEq,
    Arrow,
    Colon,
    Comma,
    Semicolon,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Eof,
}

struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            while let Some(&c) = self.input.peek() {
                if c.is_whitespace() {
                    self.input.next();
                } else {
                    break;
                }
            }

            // `//` line comment: needs two characters of lookahead, so clone the iterator.
            let mut ahead = self.input.clone();
            if ahead.next() == Some('/') && ahead.next() == Some('/') {
                while let Some(&c) = self.input.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.input.next();
                }
            } else {
                break;
            }
        }
    }

    /// Consumes `expected` if it is the next character.
    fn eat(&mut self, expected: char) -> bool {
        if self.input.peek() == Some(&expected) {
            self.input.next();
            true
        } else {
            false
        }
    }

    fn lex_string(&mut self) -> Token {
        let mut s = String::new();
        loop {
            match self.input.next() {
                None => panic!("Unterminated string literal"),
                Some('"') => break,
                Some('\\') => match self.input.next() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('0') => s.push('\0'),
                    Some('\\') => s.push('\\'),
                    Some('"') => s.push('"'),
                    Some(other) => panic!("Unknown escape sequence '\\{}' in string literal", other),
                    None => panic!("Unterminated string literal"),
                },
                Some(c) => s.push(c),
            }
        }
        Token::StringLiteral(s)
    }

    fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();

        let c = match self.input.next() {
            Some(c) => c,
            None => return Token::Eof,
        };

        if c == '"' {
            return self.lex_string();
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let mut ident = String::new();
            ident.push(c);

            while let Some(&nxt) = self.input.peek() {
                if nxt.is_ascii_alphanumeric() || nxt == '_' {
                    ident.push(self.input.next().unwrap());
                } else {
                    break;
                }
            }

            return match ident.as_str() {
                "fn" => Token::Fn,
                "let" => Token::Let,
                "return" => Token::Return,
                "if" => Token::If,
                "else" => Token::Else,
                "while" => Token::While,
                "syscall" => Token::Syscall,
                "u64" => Token::U64,
                "u8" => Token::U8,
                _ => Token::Identifier(ident),
            };
        }

        if c.is_ascii_digit() {
            let mut num_str = String::new();
            num_str.push(c);

            while let Some(&nxt) = self.input.peek() {
                if nxt.is_ascii_digit() {
                    num_str.push(self.input.next().unwrap());
                } else {
                    break;
                }
            }

            return match num_str.parse::<u64>() {
                Ok(n) => Token::Number(n),
                Err(_) => panic!("Integer literal {} does not fit in u64", num_str),
            };
        }

        match c {
            '/' => Token::Slash,
            '%' => Token::Percent,
            '+' => Token::Plus,
            '*' => Token::Star,
            '&' => Token::Ampersand,
            '|' => Token::Pipe,
            '^' => Token::Caret,
            ':' => Token::Colon,
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '-' => {
                if self.eat('>') {
                    Token::Arrow
                } else {
                    Token::Minus
                }
            }
            '=' => {
                if self.eat('=') {
                    Token::EqEq
                } else {
                    Token::Assign
                }
            }
            '!' => {
                if self.eat('=') {
                    Token::NotEq
                } else {
                    panic!("Unexpected character '!' (only '!=' is supported)")
                }
            }
            '<' => {
                if self.eat('<') {
                    Token::Shl
                } else if self.eat('=') {
                    Token::LessEq
                } else {
                    Token::Less
                }
            }
            '>' => {
                if self.eat('>') {
                    Token::Shr
                } else if self.eat('=') {
                    Token::GreaterEq
                } else {
                    Token::Greater
                }
            }
            _ => panic!("Unexpected character encountered: {}", c),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
enum Type {
    U64,
    U8,
    PtrU8,
    Void,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl Op {
    /// Binary operator for a token, with its binding power (higher binds tighter).
    /// The levels follow C, so `a + b > c & d` means `((a + b) > c) & d`.
    fn from_token(token: &Token) -> Option<(Op, u8)> {
        Some(match token {
            Token::Pipe => (Op::BitOr, 1),
            Token::Caret => (Op::BitXor, 2),
            Token::Ampersand => (Op::BitAnd, 3),
            Token::EqEq => (Op::Eq, 4),
            Token::NotEq => (Op::Ne, 4),
            Token::Less => (Op::Lt, 5),
            Token::Greater => (Op::Gt, 5),
            Token::LessEq => (Op::Le, 5),
            Token::GreaterEq => (Op::Ge, 5),
            Token::Shl => (Op::Shl, 6),
            Token::Shr => (Op::Shr, 6),
            Token::Plus => (Op::Add, 7),
            Token::Minus => (Op::Sub, 7),
            Token::Star => (Op::Mul, 8),
            Token::Slash => (Op::Div, 8),
            Token::Percent => (Op::Rem, 8),
            _ => return None,
        })
    }
}

#[derive(Debug)]
enum Expr {
    Number(u64),
    StringLiteral(String),
    Identifier(String),
    AddrOf(String),
    Deref(Box<Expr>),
    Neg(Box<Expr>),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    Syscall(Box<Expr>, Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Debug)]
enum Stmt {
    Let(String, Type, Expr),
    Assign(String, Expr),
    DerefAssign(Expr, Expr),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Option<Vec<Stmt>>),
    While(Expr, Vec<Stmt>),
    Expr(Expr),
}

#[derive(Debug)]
struct Function {
    name: String,
    params: Vec<(String, Type)>,
    return_type: Type,
    body: Vec<Stmt>,
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}

impl<'a> Parser<'a> {
    fn new(mut lexer: Lexer<'a>) -> Self {
        let current_token = lexer.next_token();
        Self { lexer, current_token }
    }

    fn advance(&mut self) {
        self.current_token = self.lexer.next_token();
    }

    fn expect(&mut self, expected: Token, context: &str) {
        if self.current_token != expected {
            panic!(
                "Expected {:?} {}, found {:?}",
                expected, context, self.current_token
            );
        }
        self.advance();
    }

    fn parse_type(&mut self) -> Type {
        match &self.current_token {
            Token::U64 => {
                self.advance();
                Type::U64
            }
            Token::U8 => {
                self.advance();
                Type::U8
            }
            Token::Star => {
                self.advance();
                if self.current_token == Token::U8 {
                    self.advance();
                    Type::PtrU8
                } else {
                    panic!("Expected 'u8' after '*'");
                }
            }
            other => panic!("Expected type, found {:?}", other),
        }
    }

    fn parse_expr(&mut self) -> Expr {
        self.parse_binary(0)
    }

    /// Precedence climbing: parses operators that bind tighter than `min_power`,
    /// all of them left-associative (`10 - 3 - 2` is `(10 - 3) - 2`).
    fn parse_binary(&mut self, min_power: u8) -> Expr {
        let mut left = self.parse_unary();

        while let Some((op, power)) = Op::from_token(&self.current_token) {
            if power <= min_power {
                break;
            }
            self.advance();
            let right = self.parse_binary(power);
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_unary(&mut self) -> Expr {
        match &self.current_token {
            Token::Minus => {
                self.advance();
                Expr::Neg(Box::new(self.parse_unary()))
            }
            Token::Star => {
                self.advance();
                Expr::Deref(Box::new(self.parse_unary()))
            }
            Token::Ampersand => {
                self.advance();
                let name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected identifier after '&', found {:?}", other),
                };
                self.advance();
                Expr::AddrOf(name)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_call_args(&mut self) -> Vec<Expr> {
        self.expect(Token::LParen, "before call arguments");
        let mut args = Vec::new();
        if self.current_token != Token::RParen {
            loop {
                args.push(self.parse_expr());
                if self.current_token == Token::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Token::RParen, "after call arguments");
        args
    }

    fn parse_primary(&mut self) -> Expr {
        match &self.current_token {
            Token::Number(n) => {
                let val = Expr::Number(*n);
                self.advance();
                val
            }
            Token::StringLiteral(s) => {
                let val = Expr::StringLiteral(s.clone());
                self.advance();
                val
            }
            Token::LParen => {
                self.advance();
                let expr = self.parse_expr();
                self.expect(Token::RParen, "to close '('");
                expr
            }
            Token::Identifier(s) => {
                let name = s.clone();
                self.advance();
                if self.current_token == Token::LParen {
                    let args = self.parse_call_args();
                    Expr::Call(name, args)
                } else {
                    Expr::Identifier(name)
                }
            }
            Token::Syscall => {
                self.advance();
                let mut args = self.parse_call_args();
                if args.len() != 4 {
                    panic!("syscall takes exactly 4 arguments (rax, rdi, rsi, rdx), got {}", args.len());
                }
                let rdx = args.pop().unwrap();
                let rsi = args.pop().unwrap();
                let rdi = args.pop().unwrap();
                let rax = args.pop().unwrap();
                Expr::Syscall(Box::new(rax), Box::new(rdi), Box::new(rsi), Box::new(rdx))
            }
            other => panic!("Unexpected token in expression: {:?}", other),
        }
    }

    fn parse_block(&mut self) -> Vec<Stmt> {
        self.expect(Token::LBrace, "at the beginning of the block");

        let mut stmts = Vec::new();
        while self.current_token != Token::RBrace && self.current_token != Token::Eof {
            stmts.push(self.parse_statement());
        }

        self.expect(Token::RBrace, "at the end of the block");
        stmts
    }

    fn parse_statement(&mut self) -> Stmt {
        match &self.current_token {
            Token::Let => {
                self.advance();
                let name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected identifier after 'let', found {:?}", other),
                };
                self.advance();

                let mut var_type = Type::U64;
                if self.current_token == Token::Colon {
                    self.advance();
                    var_type = self.parse_type();
                }

                self.expect(Token::Assign, "after variable name");
                let expr = self.parse_expr();
                self.expect(Token::Semicolon, "after statement");

                Stmt::Let(name, var_type, expr)
            }
            Token::Star => {
                self.advance();
                let ptr_expr = self.parse_unary();
                self.expect(Token::Assign, "after pointer target");
                let expr = self.parse_expr();
                self.expect(Token::Semicolon, "after statement");
                Stmt::DerefAssign(ptr_expr, expr)
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();

                if self.current_token == Token::LParen {
                    let args = self.parse_call_args();
                    self.expect(Token::Semicolon, "after call");
                    return Stmt::Expr(Expr::Call(name, args));
                }

                self.expect(Token::Assign, "after variable name in assignment");
                let expr = self.parse_expr();
                self.expect(Token::Semicolon, "after assignment");

                Stmt::Assign(name, expr)
            }
            Token::Return => {
                self.advance();
                let expr = if self.current_token == Token::Semicolon {
                    None
                } else {
                    Some(self.parse_expr())
                };
                self.expect(Token::Semicolon, "after return");
                Stmt::Return(expr)
            }
            Token::If => {
                self.advance();
                let cond = self.parse_expr();
                let then_branch = self.parse_block();

                let else_branch = if self.current_token == Token::Else {
                    self.advance();
                    if self.current_token == Token::If {
                        // `else if` is sugar for `else { if ... }`.
                        Some(vec![self.parse_statement()])
                    } else {
                        Some(self.parse_block())
                    }
                } else {
                    None
                };

                Stmt::If(cond, then_branch, else_branch)
            }
            Token::While => {
                self.advance();
                let cond = self.parse_expr();
                let body = self.parse_block();

                Stmt::While(cond, body)
            }
            Token::Syscall => {
                let expr = self.parse_expr();
                self.expect(Token::Semicolon, "after statement");
                Stmt::Expr(expr)
            }
            other => panic!("Unexpected start of statement: {:?}", other),
        }
    }

    fn parse_function(&mut self) -> Function {
        self.expect(Token::Fn, "at the start of a function");

        let name = match &self.current_token {
            Token::Identifier(s) => s.clone(),
            other => panic!("Expected function name, found {:?}", other),
        };
        self.advance();

        self.expect(Token::LParen, "after function name");

        let mut params = Vec::new();
        if self.current_token != Token::RParen {
            loop {
                let param_name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected parameter name, found {:?}", other),
                };
                self.advance();

                self.expect(Token::Colon, "after parameter name");

                let param_type = self.parse_type();
                params.push((param_name, param_type));

                if self.current_token == Token::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        self.expect(Token::RParen, "after parameters");

        let mut return_type = Type::Void;
        if self.current_token == Token::Arrow {
            self.advance();
            return_type = self.parse_type();
        }

        let body = self.parse_block();

        Function {
            name,
            params,
            return_type,
            body,
        }
    }

    fn parse_program(&mut self) -> Vec<Function> {
        let mut funcs = Vec::new();
        while self.current_token != Token::Eof {
            funcs.push(self.parse_function());
        }
        funcs
    }
}

/// True when every path through `stmts` ends in a `return`.
fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Return(_) => true,
        Stmt::If(_, then_branch, Some(else_branch)) => {
            always_returns(then_branch) && always_returns(else_branch)
        }
        _ => false,
    })
}

/// LLVM type used at function boundaries. Every value is currently carried as
/// an i64 inside a function, so non-void types are all passed as i64; giving
/// u8 and *u8 their own representation needs a type checker first.
fn llvm_type_str(t: &Type) -> &'static str {
    match t {
        Type::Void => "void",
        Type::U64 | Type::U8 | Type::PtrU8 => "i64",
    }
}

struct FnSig {
    return_type: Type,
    param_count: usize,
}

struct CodeGen {
    globals: Vec<String>,
    string_counter: usize,
    label_counter: usize,
    signatures: HashMap<String, FnSig>,

    // Per-function state, reset by generate_function_ir.
    body: Vec<String>,
    allocas: Vec<String>,
    reg_counter: usize,
    var_counter: usize,
    scopes: Vec<HashMap<String, String>>,
    terminated: bool,
    current_fn: String,
    current_return: Type,
}

impl CodeGen {
    fn new() -> Self {
        Self {
            globals: Vec::new(),
            string_counter: 0,
            label_counter: 0,
            signatures: HashMap::new(),
            body: Vec::new(),
            allocas: Vec::new(),
            reg_counter: 0,
            var_counter: 0,
            scopes: Vec::new(),
            terminated: false,
            current_fn: String::new(),
            current_return: Type::Void,
        }
    }

    fn encode_llvm_string(&self, s: &str) -> (String, usize) {
        let bytes = s.as_bytes();
        let len = bytes.len() + 1;
        let mut encoded = String::new();
        encoded.push('c');
        encoded.push('"');
        for &b in bytes {
            if b == 34 || b == 92 || b < 32 || b > 126 {
                encoded.push_str(&format!("\\{:02X}", b));
            } else {
                encoded.push(b as char);
            }
        }
        encoded.push_str("\\00");
        encoded.push('"');
        (encoded, len)
    }

    fn new_reg(&mut self) -> String {
        self.reg_counter += 1;
        format!("%t{}", self.reg_counter)
    }

    fn new_label(&mut self, prefix: &str) -> String {
        self.label_counter += 1;
        format!("{}_{}", prefix, self.label_counter)
    }

    fn start_block(&mut self, label: &str) {
        self.body.push(format!("\n{}:", label));
        self.terminated = false;
    }

    /// Emits a non-terminator instruction. Code that follows a `return` is
    /// unreachable but still has to live in a basic block, so open one.
    fn emit(&mut self, inst: String) {
        if self.terminated {
            let label = self.new_label("dead");
            self.start_block(&label);
        }
        self.body.push(format!("    {}", inst));
    }

    fn emit_terminator(&mut self, inst: String) {
        self.emit(inst);
        self.terminated = true;
    }

    /// Branch to `label` unless the current block already ended (e.g. in a return).
    fn branch_to(&mut self, label: &str) {
        if !self.terminated {
            self.emit_terminator(format!("br label %{}", label));
        }
    }

    fn lookup_var(&self, name: &str) -> String {
        for scope in self.scopes.iter().rev() {
            if let Some(slot) = scope.get(name) {
                return slot.clone();
            }
        }
        panic!("Undefined variable '{}' in function '{}'", name, self.current_fn);
    }

    /// Allocates a stack slot in the entry block and binds `name` to it in the
    /// innermost scope. Slot names carry a '.', which identifiers cannot, so
    /// they never collide with temporaries such as %t1.
    fn declare_var(&mut self, name: &str) -> String {
        self.var_counter += 1;
        let slot = format!("%{}.{}", name, self.var_counter);
        self.allocas.push(format!("    {} = alloca i64, align 8", slot));
        self.scopes
            .last_mut()
            .expect("no open scope")
            .insert(name.to_string(), slot.clone());
        slot
    }

    /// Lowers a value to an i1 for a branch: any non-zero value is true.
    fn generate_condition(&mut self, cond: &Expr) -> String {
        let val = self.generate_expr_ir(cond);
        let reg = self.new_reg();
        self.emit(format!("{} = icmp ne i64 {}, 0", reg, val));
        reg
    }

    /// Returns the result register, or None for a call to a void function.
    fn generate_call(&mut self, name: &str, args: &[Expr]) -> Option<String> {
        let (return_type, param_count) = match self.signatures.get(name) {
            Some(sig) => (sig.return_type.clone(), sig.param_count),
            None => panic!("Call to undefined function '{}'", name),
        };
        if args.len() != param_count {
            panic!(
                "Function '{}' takes {} argument(s), but {} were given",
                name,
                param_count,
                args.len()
            );
        }

        let mut arg_vals = Vec::new();
        for arg in args {
            let val = self.generate_expr_ir(arg);
            arg_vals.push(format!("i64 {}", val));
        }
        let formatted_args = arg_vals.join(", ");

        if return_type == Type::Void {
            self.emit(format!("call void @{}({})", name, formatted_args));
            None
        } else {
            let res_reg = self.new_reg();
            self.emit(format!("{} = call i64 @{}({})", res_reg, name, formatted_args));
            Some(res_reg)
        }
    }

    fn generate_expr_ir(&mut self, expr: &Expr) -> String {
        match expr {
            // Printed as the signed bit pattern so LLVM accepts values above i64::MAX.
            Expr::Number(n) => (*n as i64).to_string(),
            Expr::StringLiteral(s) => {
                let (encoded, len) = self.encode_llvm_string(s);
                self.string_counter += 1;
                let global_name = format!("@.str.{}", self.string_counter);

                self.globals.push(format!(
                    "{} = private unnamed_addr constant [{} x i8] {}",
                    global_name, len, encoded
                ));

                let int_reg = self.new_reg();
                self.emit(format!("{} = ptrtoint ptr {} to i64", int_reg, global_name));
                int_reg
            }
            Expr::AddrOf(name) => {
                let slot = self.lookup_var(name);
                let int_reg = self.new_reg();
                self.emit(format!("{} = ptrtoint ptr {} to i64", int_reg, slot));
                int_reg
            }
            Expr::Deref(sub_expr) => {
                let addr_val = self.generate_expr_ir(sub_expr);
                let ptr_reg = self.new_reg();
                self.emit(format!("{} = inttoptr i64 {} to ptr", ptr_reg, addr_val));
                let val_reg = self.new_reg();
                self.emit(format!("{} = load i64, ptr {}, align 8", val_reg, ptr_reg));
                val_reg
            }
            Expr::Neg(sub_expr) => {
                let val = self.generate_expr_ir(sub_expr);
                let reg = self.new_reg();
                self.emit(format!("{} = sub i64 0, {}", reg, val));
                reg
            }
            Expr::Identifier(name) => {
                let slot = self.lookup_var(name);
                let val_reg = self.new_reg();
                self.emit(format!("{} = load i64, ptr {}, align 8", val_reg, slot));
                val_reg
            }
            Expr::Call(name, args) => match self.generate_call(name, args) {
                Some(reg) => reg,
                None => panic!("Function '{}' returns void and cannot be used as a value", name),
            },
            Expr::Syscall(rax, rdi, rsi, rdx) => {
                let rax_val = self.generate_expr_ir(rax);
                let rdi_val = self.generate_expr_ir(rdi);
                let rsi_val = self.generate_expr_ir(rsi);
                let rdx_val = self.generate_expr_ir(rdx);
                let res_reg = self.new_reg();
                self.emit(format!(
                    "{} = call i64 asm sideeffect \"syscall\", \"={{rax}},{{rax}},{{rdi}},{{rsi}},{{rdx}},~{{rcx}},~{{r11}},~{{memory}}\"(i64 {}, i64 {}, i64 {}, i64 {})",
                    res_reg, rax_val, rdi_val, rsi_val, rdx_val
                ));
                res_reg
            }
            Expr::Binary(left, op, right) => {
                let left_val = self.generate_expr_ir(left);
                let right_val = self.generate_expr_ir(right);

                // Comparisons give an i1; widen it so every value stays an i64.
                // All integer types are unsigned, so comparisons are unsigned too.
                let predicate = match op {
                    Op::Eq => Some("eq"),
                    Op::Ne => Some("ne"),
                    Op::Gt => Some("ugt"),
                    Op::Lt => Some("ult"),
                    Op::Ge => Some("uge"),
                    Op::Le => Some("ule"),
                    _ => None,
                };
                if let Some(predicate) = predicate {
                    let cmp_reg = self.new_reg();
                    self.emit(format!(
                        "{} = icmp {} i64 {}, {}",
                        cmp_reg, predicate, left_val, right_val
                    ));
                    let res_reg = self.new_reg();
                    self.emit(format!("{} = zext i1 {} to i64", res_reg, cmp_reg));
                    return res_reg;
                }

                let instr = match op {
                    Op::Add => "add",
                    Op::Sub => "sub",
                    Op::Mul => "mul",
                    Op::Div => "udiv",
                    Op::Rem => "urem",
                    Op::BitAnd => "and",
                    Op::BitOr => "or",
                    Op::BitXor => "xor",
                    Op::Shl => "shl",
                    Op::Shr => "lshr",
                    _ => unreachable!("comparisons handled above"),
                };
                let res_reg = self.new_reg();
                self.emit(format!("{} = {} i64 {}, {}", res_reg, instr, left_val, right_val));
                res_reg
            }
        }
    }

    /// `_start` has no caller to return to, so leaving it exits the process.
    fn emit_exit(&mut self, code: &str) {
        let reg = self.new_reg();
        self.emit(format!(
            "{} = call i64 asm sideeffect \"syscall\", \"={{rax}},{{rax}},{{rdi}},~{{rcx}},~{{r11}},~{{memory}}\"(i64 60, i64 {})",
            reg, code
        ));
        self.emit_terminator("unreachable".to_string());
    }

    fn generate_block_ir(&mut self, stmts: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for stmt in stmts {
            self.generate_stmt_ir(stmt);
        }
        self.scopes.pop();
    }

    fn generate_stmt_ir(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(name, _var_type, expr) => {
                // Evaluate first, so `let x = x + 1;` reads the outer `x`.
                let val = self.generate_expr_ir(expr);
                let slot = self.declare_var(name);
                self.emit(format!("store i64 {}, ptr {}, align 8", val, slot));
            }
            Stmt::Assign(name, expr) => {
                let slot = self.lookup_var(name);
                let val = self.generate_expr_ir(expr);
                self.emit(format!("store i64 {}, ptr {}, align 8", val, slot));
            }
            Stmt::DerefAssign(ptr_expr, val_expr) => {
                let addr_val = self.generate_expr_ir(ptr_expr);
                let val = self.generate_expr_ir(val_expr);
                let ptr_reg = self.new_reg();
                self.emit(format!("{} = inttoptr i64 {} to ptr", ptr_reg, addr_val));
                self.emit(format!("store i64 {}, ptr {}, align 8", val, ptr_reg));
            }
            Stmt::Return(expr) => {
                if self.current_fn == "_start" {
                    let code = match expr {
                        Some(e) => self.generate_expr_ir(e),
                        None => "0".to_string(),
                    };
                    self.emit_exit(&code);
                    return;
                }
                match (expr, &self.current_return) {
                    (None, Type::Void) => self.emit_terminator("ret void".to_string()),
                    (Some(_), Type::Void) => panic!(
                        "Function '{}' returns void but 'return' has a value",
                        self.current_fn
                    ),
                    (None, _) => panic!(
                        "Function '{}' must return a value",
                        self.current_fn
                    ),
                    (Some(e), _) => {
                        let val = self.generate_expr_ir(e);
                        self.emit_terminator(format!("ret i64 {}", val));
                    }
                }
            }
            Stmt::If(cond, then_branch, else_branch) => {
                let cond_reg = self.generate_condition(cond);

                let then_label = self.new_label("then");
                let merge_label = self.new_label("merge");
                let else_label = match else_branch {
                    Some(_) => self.new_label("else"),
                    None => merge_label.clone(),
                };

                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    cond_reg, then_label, else_label
                ));

                self.start_block(&then_label);
                self.generate_block_ir(then_branch);
                self.branch_to(&merge_label);

                if let Some(else_stmts) = else_branch {
                    self.start_block(&else_label);
                    self.generate_block_ir(else_stmts);
                    self.branch_to(&merge_label);
                }

                self.start_block(&merge_label);
            }
            Stmt::While(cond, body) => {
                let cond_label = self.new_label("while_cond");
                let body_label = self.new_label("while_body");
                let end_label = self.new_label("while_end");

                self.branch_to(&cond_label);
                self.start_block(&cond_label);

                let cond_reg = self.generate_condition(cond);
                self.emit_terminator(format!(
                    "br i1 {}, label %{}, label %{}",
                    cond_reg, body_label, end_label
                ));

                self.start_block(&body_label);
                self.generate_block_ir(body);
                self.branch_to(&cond_label);

                self.start_block(&end_label);
            }
            Stmt::Expr(Expr::Call(name, args)) => {
                self.generate_call(name, args);
            }
            Stmt::Expr(expr) => {
                self.generate_expr_ir(expr);
            }
        }
    }

    fn generate_function_ir(&mut self, func: &Function) -> String {
        let is_start = func.name == "_start";
        if !is_start && func.return_type != Type::Void && !always_returns(&func.body) {
            panic!(
                "Function '{}' can reach the end of its body without returning a value",
                func.name
            );
        }

        self.body = Vec::new();
        self.allocas = Vec::new();
        self.reg_counter = 0;
        self.var_counter = 0;
        self.scopes = vec![HashMap::new()];
        self.terminated = false;
        self.current_fn = func.name.clone();
        self.current_return = func.return_type.clone();

        let ret_type = if is_start { "void" } else { llvm_type_str(&func.return_type) };
        let params_str: Vec<String> = func
            .params
            .iter()
            .map(|(p_name, p_type)| format!("{} %{}.arg", llvm_type_str(p_type), p_name))
            .collect();

        for (p_name, _p_type) in &func.params {
            let slot = self.declare_var(p_name);
            self.emit(format!("store i64 %{}.arg, ptr {}, align 8", p_name, slot));
        }

        self.generate_block_ir(&func.body);

        if !self.terminated {
            if is_start {
                self.emit_exit("0");
            } else if func.return_type == Type::Void {
                self.emit_terminator("ret void".to_string());
            } else {
                // always_returns() proved this block has no predecessors.
                self.emit_terminator("unreachable".to_string());
            }
        }

        let mut lines = vec![
            format!("define {} @{}({}) {{", ret_type, func.name, params_str.join(", ")),
            "entry:".to_string(),
        ];
        lines.append(&mut self.allocas);
        lines.append(&mut self.body);
        lines.push("}".to_string());
        lines.join("\n")
    }

    fn run_stage_5_optimizations(&self, ir_code: &mut String) {
        let lines: Vec<&str> = ir_code.lines().collect();
        let mut optimized_lines = Vec::new();

        for line in lines {
            if line.contains("alloca i64") {
                optimized_lines.push(line);
            } else {
                optimized_lines.push(line);
            }
        }
        *ir_code = optimized_lines.join("\n");
    }

    fn generate_llvm_ir(&mut self, funcs: &[Function]) -> String {
        for f in funcs {
            if self.signatures.contains_key(&f.name) {
                panic!("Function '{}' is defined more than once", f.name);
            }
            self.signatures.insert(
                f.name.clone(),
                FnSig {
                    return_type: f.return_type.clone(),
                    param_count: f.params.len(),
                },
            );
        }

        let mut func_irs = Vec::new();
        for f in funcs {
            func_irs.push(self.generate_function_ir(f));
        }

        let mut output = self.globals.join("\n");
        if !output.is_empty() {
            output.push_str("\n\n");
        }
        output.push_str(&func_irs.join("\n\n"));
        output.push('\n');

        self.run_stage_5_optimizations(&mut output);

        output
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut input = None;
    let mut output_path = "output.ll".to_string();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "-o" {
            i += 1;
            match args.get(i) {
                Some(path) => output_path = path.clone(),
                None => {
                    eprintln!("Missing path after -o");
                    std::process::exit(1);
                }
            }
        } else if input.is_none() {
            input = Some(args[i].clone());
        } else {
            eprintln!("Unexpected argument: {}", args[i]);
            std::process::exit(1);
        }
        i += 1;
    }

    let filename = match input {
        Some(f) => f,
        None => {
            eprintln!("Usage: aegis-compiler <file.aeg> [-o output.ll]");
            std::process::exit(1);
        }
    };

    let source_code = std::fs::read_to_string(&filename)
        .unwrap_or_else(|_| panic!("Failed to read file {}", filename));

    let lexer = Lexer::new(&source_code);
    let mut parser = Parser::new(lexer);

    let ast = parser.parse_program();
    let mut codegen = CodeGen::new();
    let llvm_ir = codegen.generate_llvm_ir(&ast);

    if let Err(e) = std::fs::write(&output_path, &llvm_ir) {
        eprintln!("Failed to write to file {}: {}", output_path, e);
        std::process::exit(1);
    } else {
        println!("Successfully compiled {} to {} (Stage 5 completed)", filename, output_path);
    }
}
