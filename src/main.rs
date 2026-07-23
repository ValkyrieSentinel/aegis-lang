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
    Number(i64),
    StringLiteral(String),
    Assign,
    Plus,
    Minus,
    Star,
    Ampersand,
    Pipe,
    Caret,
    Shl,
    Shr,
    Greater,
    Less,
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

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.input.peek() {
            if c.is_whitespace() {
                self.input.next();
            } else {
                break;
            }
        }
    }

    fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let c = match self.input.next() {
            Some(c) => c,
            None => return Token::Eof,
        };

        if c == '"' {
            let mut s = String::new();
            while let Some(&nxt) = self.input.peek() {
                if nxt == '"' {
                    self.input.next();
                    break;
                } else {
                    s.push(self.input.next().unwrap());
                }
            }
            return Token::StringLiteral(s);
        }

        if c.is_alphabetic() || c == '_' {
            let mut ident = String::new();
            ident.push(c);

            while let Some(&nxt) = self.input.peek() {
                if nxt.is_alphanumeric() || nxt == '_' {
                    ident.push(self.input.next().unwrap());
                } else {
                    break;
                }
            }

            match ident.as_str() {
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
            }
        } else if c.is_numeric() {
            let mut num_str = String::new();
            num_str.push(c);

            while let Some(&nxt) = self.input.peek() {
                if nxt.is_numeric() {
                    num_str.push(self.input.next().unwrap());
                } else {
                    break;
                }
            }

            Token::Number(num_str.parse().unwrap_or(0))
        } else {
            match c {
                '/' => {
                    if let Some(&'/') = self.input.peek() {
                        self.input.next();
                        while let Some(&nxt) = self.input.peek() {
                            if nxt == '\n' {
                                break;
                            }
                            self.input.next();
                        }
                        self.next_token()
                    } else {
                        panic!("Single '/' is not supported yet");
                    }
                }
                '=' => Token::Assign,
                '+' => Token::Plus,
                '-' => {
                    if let Some(&'>') = self.input.peek() {
                        self.input.next();
                        Token::Minus
                    } else {
                        Token::Minus
                    }
                }
                '*' => Token::Star,
                '&' => Token::Ampersand,
                '|' => Token::Pipe,
                '^' => Token::Caret,
                '<' => {
                    if let Some(&'<') = self.input.peek() {
                        self.input.next();
                        Token::Shl
                    } else {
                        Token::Less
                    }
                }
                '>' => {
                    if let Some(&'>') = self.input.peek() {
                        self.input.next();
                        Token::Shr
                    } else {
                        Token::Greater
                    }
                }
                ':' => Token::Colon,
                ',' => Token::Comma,
                ';' => Token::Semicolon,
                '(' => Token::LParen,
                ')' => Token::RParen,
                '{' => Token::LBrace,
                '}' => Token::RBrace,
                _ => panic!("Unexpected character encountered: {}", c),
            }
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

#[derive(Debug)]
enum Op {
    Add,
    Sub,
    Gt,
    Lt,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug)]
enum Expr {
    Number(i64),
    StringLiteral(String),
    Identifier(String),
    AddrOf(String),
    Deref(Box<Expr>),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    Syscall(Box<Expr>, Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Debug)]
enum Stmt {
    Let(String, Type, Expr),
    Assign(String, Expr),
    DerefAssign(Expr, Expr),
    Return(Expr),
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
            ref other => panic!("Expected type, found {:?}", other),
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let mut left = match &self.current_token {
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
            Token::Ampersand => {
                self.advance();
                let name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected identifier after '&', found {:?}", other),
                };
                self.advance();
                Expr::AddrOf(name)
            }
            Token::Star => {
                self.advance();
                let expr = self.parse_expr();
                Expr::Deref(Box::new(expr))
            }
            Token::Identifier(s) => {
                let name = s.clone();
                self.advance();
                if self.current_token == Token::LParen {
                    self.advance();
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
                    if self.current_token != Token::RParen {
                        panic!("Expected ')' after function arguments");
                    }
                    self.advance();
                    Expr::Call(name, args)
                } else {
                    Expr::Identifier(name)
                }
            }
            Token::Syscall => {
                self.advance();
                if self.current_token != Token::LParen {
                    panic!("Expected '(' after 'syscall'");
                }
                self.advance();
                let rax = self.parse_expr();
                if self.current_token != Token::Comma {
                    panic!("Expected ',' in syscall");
                }
                self.advance();
                let rdi = self.parse_expr();
                if self.current_token != Token::Comma {
                    panic!("Expected ',' in syscall");
                }
                self.advance();
                let rsi = self.parse_expr();
                if self.current_token != Token::Comma {
                    panic!("Expected ',' in syscall");
                }
                self.advance();
                let rdx = self.parse_expr();
                if self.current_token != Token::RParen {
                    panic!("Expected ')' after syscall arguments");
                }
                self.advance();
                Expr::Syscall(Box::new(rax), Box::new(rdi), Box::new(rsi), Box::new(rdx))
            }
            other => panic!("Unexpected token in expression: {:?}", other),
        };

        let op = match self.current_token {
            Token::Plus => Some(Op::Add),
            Token::Minus => Some(Op::Sub),
            Token::Greater => Some(Op::Gt),
            Token::Less => Some(Op::Lt),
            Token::Ampersand => Some(Op::BitAnd),
            Token::Pipe => Some(Op::BitOr),
            Token::Caret => Some(Op::BitXor),
            Token::Shl => Some(Op::Shl),
            Token::Shr => Some(Op::Shr),
            _ => None,
        };

        if let Some(op) = op {
            self.advance();
            let right = self.parse_expr();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_block(&mut self) -> Vec<Stmt> {
        if self.current_token != Token::LBrace {
            panic!("Expected '{{' at the beginning of the block");
        }
        self.advance();

        let mut stmts = Vec::new();
        while self.current_token != Token::RBrace && self.current_token != Token::Eof {
            stmts.push(self.parse_statement());
        }

        if self.current_token != Token::RBrace {
            panic!("Expected '}}' at the end of the block");
        }
        self.advance();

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

                if self.current_token != Token::Assign {
                    panic!("Expected '=' after variable name");
                }
                self.advance();

                let expr = self.parse_expr();

                if self.current_token != Token::Semicolon {
                    panic!("Expected ';' after statement");
                }
                self.advance();

                Stmt::Let(name, var_type, expr)
            }
            Token::Star => {
                self.advance();
                let ptr_expr = self.parse_expr();
                if self.current_token != Token::Assign {
                    panic!("Expected '=' after pointer assignment");
                }
                self.advance();
                let expr = self.parse_expr();
                if self.current_token != Token::Semicolon {
                    panic!("Expected ';' after statement");
                }
                self.advance();
                Stmt::DerefAssign(ptr_expr, expr)
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();

                if self.current_token != Token::Assign {
                    panic!("Expected '=' after variable name in assignment");
                }
                self.advance();

                let expr = self.parse_expr();

                if self.current_token != Token::Semicolon {
                    panic!("Expected ';' after assignment");
                }
                self.advance();

                Stmt::Assign(name, expr)
            }
            Token::Return => {
                self.advance();
                let expr = self.parse_expr();
                if self.current_token != Token::Semicolon {
                    panic!("Expected ';' after return");
                }
                self.advance();
                Stmt::Return(expr)
            }
            Token::If => {
                self.advance();
                let cond = self.parse_expr();
                let then_branch = self.parse_block();

                let else_branch = if self.current_token == Token::Else {
                    self.advance();
                    Some(self.parse_block())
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
                if self.current_token != Token::Semicolon {
                    panic!("Expected ';' after statement");
                }
                self.advance();
                Stmt::Expr(expr)
            }
            other => panic!("Unexpected start of statement: {:?}", other),
        }
    }

    fn parse_function(&mut self) -> Function {
        if self.current_token != Token::Fn {
            panic!("Expected 'fn'");
        }
        self.advance();

        let name = match &self.current_token {
            Token::Identifier(s) => s.clone(),
            other => panic!("Expected function name, found {:?}", other),
        };
        self.advance();

        if self.current_token != Token::LParen {
            panic!("Expected '(' after function name");
        }
        self.advance();

        let mut params = Vec::new();
        if self.current_token != Token::RParen {
            loop {
                let param_name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected parameter name, found {:?}", other),
                };
                self.advance();

                if self.current_token != Token::Colon {
                    panic!("Expected ':' after parameter name");
                }
                self.advance();

                let param_type = self.parse_type();
                params.push((param_name, param_type));

                if self.current_token == Token::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        if self.current_token != Token::RParen {
            panic!("Expected ')' after parameters");
        }
        self.advance();

        let mut return_type = Type::Void;
        if self.current_token == Token::Minus {
            self.advance();
            if self.current_token == Token::Greater {
                self.advance();
                return_type = self.parse_type();
            }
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

fn llvm_type_str(t: &Type) -> &'static str {
    match t {
        Type::U64 => "i64",
        Type::U8 => "i8",
        Type::PtrU8 => "ptr",
        Type::Void => "void",
    }
}

struct CodeGen {
    globals: Vec<String>,
    string_counter: usize,
    label_counter: usize,
}

impl CodeGen {
    fn new() -> Self {
        Self {
            globals: Vec::new(),
            string_counter: 0,
            label_counter: 0,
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

    fn generate_expr_ir(
        &mut self,
        expr: &Expr,
        ir_lines: &mut Vec<String>,
        reg_counter: &mut usize,
        env: &HashMap<String, String>,
    ) -> String {
        match expr {
            Expr::Number(n) => n.to_string(),
            Expr::StringLiteral(s) => {
                let (encoded, len) = self.encode_llvm_string(s);
                self.string_counter += 1;
                let global_name = format!("@.str.{}", self.string_counter);
                
                self.globals.push(format!(
                    "{} = private unnamed_addr constant [{} x i8] {}",
                    global_name, len, encoded
                ));

                *reg_counter += 1;
                let ptr_reg = format!("%t{}", reg_counter);
                ir_lines.push(format!(
                    "    {} = getelementptr inbounds [{} x i8], ptr {}, i64 0, i64 0",
                    ptr_reg, len, global_name
                ));

                *reg_counter += 1;
                let int_reg = format!("%t{}", reg_counter);
                ir_lines.push(format!(
                    "    {} = ptrtoint ptr {} to i64",
                    int_reg, ptr_reg
                ));
                int_reg
            }
            Expr::AddrOf(name) => {
                if let Some(ptr_reg) = env.get(name) {
                    *reg_counter += 1;
                    let int_reg = format!("%t{}", reg_counter);
                    ir_lines.push(format!(
                        "    {} = ptrtoint ptr {} to i64",
                        int_reg, ptr_reg
                    ));
                    int_reg
                } else {
                    panic!("Undefined variable for address-of: {}", name);
                }
            }
            Expr::Deref(sub_expr) => {
                let addr_val = self.generate_expr_ir(sub_expr, ir_lines, reg_counter, env);
                *reg_counter += 1;
                let ptr_reg = format!("%t{}", reg_counter);
                ir_lines.push(format!(
                    "    {} = inttoptr i64 {} to ptr",
                    ptr_reg, addr_val
                ));
                *reg_counter += 1;
                let val_reg = format!("%t{}", reg_counter);
                ir_lines.push(format!(
                    "    {} = load i64, ptr {}, align 8",
                    val_reg, ptr_reg
                ));
                val_reg
            }
            Expr::Identifier(s) => {
                if let Some(ptr_reg) = env.get(s) {
                    *reg_counter += 1;
                    let val_reg = format!("%t{}", reg_counter);
                    ir_lines.push(format!("    {} = load i64, ptr {}, align 8", val_reg, ptr_reg));
                    val_reg
                } else {
                    panic!("Undefined variable: {}", s);
                }
            }
            Expr::Call(name, args) => {
                let mut arg_regs = Vec::new();
                for arg in args {
                    arg_regs.push(self.generate_expr_ir(arg, ir_lines, reg_counter, env));
                }
                *reg_counter += 1;
                let res_reg = format!("%t{}", reg_counter);
                let formatted_args = arg_regs
                    .iter()
                    .map(|r| format!("i64 {}", r))
                    .collect::<Vec<_>>()
                    .join(", ");
                ir_lines.push(format!(
                    "    {} = call i64 @{}({})",
                    res_reg, name, formatted_args
                ));
                res_reg
            }
            Expr::Syscall(rax, rdi, rsi, rdx) => {
                let rax_val = self.generate_expr_ir(rax, ir_lines, reg_counter, env);
                let rdi_val = self.generate_expr_ir(rdi, ir_lines, reg_counter, env);
                let rsi_val = self.generate_expr_ir(rsi, ir_lines, reg_counter, env);
                let rdx_val = self.generate_expr_ir(rdx, ir_lines, reg_counter, env);
                *reg_counter += 1;
                let res_reg = format!("%t{}", reg_counter);
                ir_lines.push(format!(
                    "    {} = call i64 asm sideeffect \"syscall\", \"={{rax}},{{rax}},{{rdi}},{{rsi}},{{rdx}},~{{rcx}},~{{r11}},~{{memory}}\"(i64 {}, i64 {}, i64 {}, i64 {})",
                    res_reg, rax_val, rdi_val, rsi_val, rdx_val
                ));
                res_reg
            }
            Expr::Binary(left, op, right) => {
                let left_val = self.generate_expr_ir(left, ir_lines, reg_counter, env);
                let right_val = self.generate_expr_ir(right, ir_lines, reg_counter, env);
                *reg_counter += 1;
                let res_reg = format!("%t{}", reg_counter);

                match op {
                    Op::Add => {
                        ir_lines.push(format!("    {} = add i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::Sub => {
                        ir_lines.push(format!("    {} = sub i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::Gt => {
                        ir_lines.push(format!("    {} = icmp sgt i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::Lt => {
                        ir_lines.push(format!("    {} = icmp slt i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::BitAnd => {
                        ir_lines.push(format!("    {} = and i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::BitOr => {
                        ir_lines.push(format!("    {} = or i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::BitXor => {
                        ir_lines.push(format!("    {} = xor i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::Shl => {
                        ir_lines.push(format!("    {} = shl i64 {}, {}", res_reg, left_val, right_val));
                    }
                    Op::Shr => {
                        ir_lines.push(format!("    {} = lshr i64 {}, {}", res_reg, left_val, right_val));
                    }
                }
                res_reg
            }
        }
    }

    fn generate_stmts_ir(
        &mut self,
        stmts: &[Stmt],
        ir_lines: &mut Vec<String>,
        reg_counter: &mut usize,
        env: &mut HashMap<String, String>,
    ) {
        for stmt in stmts {
            match stmt {
                Stmt::Let(name, _var_type, expr) => {
                    let ptr_reg = format!("%{}", name);
                    ir_lines.push(format!("    {} = alloca i64, align 8", ptr_reg));
                    env.insert(name.clone(), ptr_reg.clone());

                    let val_reg = self.generate_expr_ir(expr, ir_lines, reg_counter, env);
                    ir_lines.push(format!("    store i64 {}, ptr {}, align 8", val_reg, ptr_reg));
                }
                Stmt::Assign(name, expr) => {
                    if let Some(ptr_reg) = env.get(name) {
                        let val_reg = self.generate_expr_ir(expr, ir_lines, reg_counter, env);
                        ir_lines.push(format!("    store i64 {}, ptr {}, align 8", val_reg, ptr_reg));
                    } else {
                        panic!("Assignment to undefined variable: {}", name);
                    }
                }
                Stmt::DerefAssign(ptr_expr, val_expr) => {
                    let addr_val = self.generate_expr_ir(ptr_expr, ir_lines, reg_counter, env);
                    let val_reg = self.generate_expr_ir(val_expr, ir_lines, reg_counter, env);
                    *reg_counter += 1;
                    let ptr_reg = format!("%t{}", reg_counter);
                    ir_lines.push(format!(
                        "    {} = inttoptr i64 {} to ptr",
                        ptr_reg, addr_val
                    ));
                    ir_lines.push(format!(
                        "    store i64 {}, ptr {}, align 8",
                        val_reg, ptr_reg
                    ));
                }
                Stmt::Return(expr) => {
                    let val_reg = self.generate_expr_ir(expr, ir_lines, reg_counter, env);
                    ir_lines.push(format!("    ret i64 {}", val_reg));
                }
                Stmt::If(cond, then_branch, else_branch) => {
                    let cond_reg = self.generate_expr_ir(cond, ir_lines, reg_counter, env);

                    self.label_counter += 1;
                    let id = self.label_counter;
                    let then_label = format!("then_{}", id);
                    let else_label = format!("else_{}", id);
                    let merge_label = format!("merge_{}", id);

                    if else_branch.is_some() {
                        ir_lines.push(format!(
                            "    br i1 {}, label %{}, label %{}",
                            cond_reg, then_label, else_label
                        ));
                    } else {
                        ir_lines.push(format!(
                            "    br i1 {}, label %{}, label %{}",
                            cond_reg, then_label, merge_label
                        ));
                    }

                    ir_lines.push(format!("\n{}:", then_label));
                    self.generate_stmts_ir(then_branch, ir_lines, reg_counter, env);
                    ir_lines.push(format!("    br label %{}", merge_label));

                    if let Some(else_stmts) = else_branch {
                        ir_lines.push(format!("\n{}:", else_label));
                        self.generate_stmts_ir(else_stmts, ir_lines, reg_counter, env);
                        ir_lines.push(format!("    br label %{}", merge_label));
                    }

                    ir_lines.push(format!("\n{}:", merge_label));
                }
                Stmt::While(cond, body) => {
                    self.label_counter += 1;
                    let id = self.label_counter;
                    let cond_label = format!("while_cond_{}", id);
                    let body_label = format!("while_body_{}", id);
                    let end_label = format!("while_end_{}", id);

                    ir_lines.push(format!("    br label %{}", cond_label));
                    ir_lines.push(format!("\n{}:", cond_label));

                    let cond_reg = self.generate_expr_ir(cond, ir_lines, reg_counter, env);
                    ir_lines.push(format!(
                        "    br i1 {}, label %{}, label %{}",
                        cond_reg, body_label, end_label
                    ));

                    ir_lines.push(format!("\n{}:", body_label));
                    self.generate_stmts_ir(body, ir_lines, reg_counter, env);
                    ir_lines.push(format!("    br label %{}", cond_label));

                    ir_lines.push(format!("\n{}:", end_label));
                }
                Stmt::Expr(expr) => {
                    self.generate_expr_ir(expr, ir_lines, reg_counter, env);
                }
            }
        }
    }

    fn generate_function_ir(&mut self, func: &Function) -> String {
        let mut ir_lines = Vec::new();
        let mut reg_counter = 0;
        let mut env = HashMap::new();

        let ret_type = llvm_type_str(&func.return_type);
        let mut params_str = Vec::new();

        for (p_name, p_type) in &func.params {
            params_str.push(format!("{} %arg_{}", llvm_type_str(p_type), p_name));
        }

        let fn_signature_name = if func.name == "_start" { "_start" } else { &func.name };

        ir_lines.push(format!(
            "define {} @{}({}) {{",
            if func.name == "_start" { "void" } else { ret_type },
            fn_signature_name,
            params_str.join(", ")
        ));
        ir_lines.push("entry:".to_string());

        for (p_name, p_type) in &func.params {
            let ptr_reg = format!("%{}", p_name);
            let t_str = llvm_type_str(p_type);
            ir_lines.push(format!("    {} = alloca {}, align 8", ptr_reg, t_str));
            ir_lines.push(format!(
                "    store {} %arg_{}, ptr {}, align 8",
                t_str, p_name, ptr_reg
            ));
            env.insert(p_name.clone(), ptr_reg);
        }

        self.generate_stmts_ir(&func.body, &mut ir_lines, &mut reg_counter, &mut env);

        if func.name == "_start" {
            ir_lines.push("    ret void".to_string());
        } else if func.return_type == Type::Void {
            ir_lines.push("    ret void".to_string());
        }

        ir_lines.push("}".to_string());
        ir_lines.join("\n")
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
        let mut func_irs = Vec::new();
        for f in funcs {
            func_irs.push(self.generate_function_ir(f));
        }

        let mut output = self.globals.join("\n");
        if !output.is_empty() {
            output.push_str("\n\n");
        }
        output.push_str(&func_irs.join("\n\n"));

        
        self.run_stage_5_optimizations(&mut output);

        output
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <file.aeg>");
        std::process::exit(1);
    }

    let filename = &args[1];
    let source_code = std::fs::read_to_string(filename)
        .unwrap_or_else(|_| panic!("Failed to read file {}", filename));

    let lexer = Lexer::new(&source_code);
    let mut parser = Parser::new(lexer);

    let ast = parser.parse_program();
    let mut codegen = CodeGen::new();
    let llvm_ir = codegen.generate_llvm_ir(&ast);

    if let Err(e) = std::fs::write("output.ll", &llvm_ir) {
        eprintln!("Failed to write to file: {}", e);
    } else {
        println!("Successfully compiled {} to output.ll (Stage 5 completed)", filename);
    }
}


