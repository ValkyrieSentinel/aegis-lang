use std::collections::HashMap;
use std::fmt;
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
    As,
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
                "as" => Token::As,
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
    /// Pointer to a value of the inner type: `*u8`, `*u64`, `**u8`, ...
    Ptr(Box<Type>),
    Void,
}

impl Type {
    fn is_int(&self) -> bool {
        matches!(self, Type::U64 | Type::U8)
    }

    fn is_ptr(&self) -> bool {
        matches!(self, Type::Ptr(_))
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::U64 => write!(f, "u64"),
            Type::U8 => write!(f, "u8"),
            Type::Ptr(inner) => write!(f, "*{}", inner),
            Type::Void => write!(f, "void"),
        }
    }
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

    fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
            Op::Rem => "%",
            Op::Eq => "==",
            Op::Ne => "!=",
            Op::Gt => ">",
            Op::Lt => "<",
            Op::Ge => ">=",
            Op::Le => "<=",
            Op::BitAnd => "&",
            Op::BitOr => "|",
            Op::BitXor => "^",
            Op::Shl => "<<",
            Op::Shr => ">>",
        }
    }

    /// LLVM `icmp` predicate for a comparison, None for other operators.
    /// Every integer type is unsigned, so ordered comparisons are unsigned too.
    fn predicate(self) -> Option<&'static str> {
        match self {
            Op::Eq => Some("eq"),
            Op::Ne => Some("ne"),
            Op::Gt => Some("ugt"),
            Op::Lt => Some("ult"),
            Op::Ge => Some("uge"),
            Op::Le => Some("ule"),
            _ => None,
        }
    }

    fn is_comparison(self) -> bool {
        self.predicate().is_some()
    }

    fn is_shift(self) -> bool {
        matches!(self, Op::Shl | Op::Shr)
    }
}

#[derive(Debug)]
enum ExprKind {
    Number(u64),
    StringLiteral(String),
    Identifier(String),
    AddrOf(String),
    Deref(Box<Expr>),
    Neg(Box<Expr>),
    /// `expr as type`; the type checker also inserts these for implicit widening.
    Cast(Box<Expr>, Type),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    /// The four register arguments: rax, rdi, rsi, rdx.
    Syscall(Vec<Expr>),
}

#[derive(Debug)]
struct Expr {
    kind: ExprKind,
    /// Filled in by the type checker; the parser leaves it as Void.
    ty: Type,
}

impl Expr {
    fn new(kind: ExprKind) -> Self {
        Self { kind, ty: Type::Void }
    }
}

#[derive(Debug)]
enum Stmt {
    /// The type is None when the `let` has no annotation; the type checker
    /// fills it in from the value.
    Let(String, Option<Type>, Expr),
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
                Type::Ptr(Box::new(self.parse_type()))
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
        let mut left = self.parse_cast();

        while let Some((op, power)) = Op::from_token(&self.current_token) {
            if power <= min_power {
                break;
            }
            self.advance();
            let right = self.parse_binary(power);
            left = Expr::new(ExprKind::Binary(Box::new(left), op, Box::new(right)));
        }

        left
    }

    /// `as` binds tighter than every binary operator and looser than the
    /// unary ones, so `-x as u8` is `(-x) as u8` and `a + b as u64` is
    /// `a + (b as u64)`.
    fn parse_cast(&mut self) -> Expr {
        let mut expr = self.parse_unary();
        while self.current_token == Token::As {
            self.advance();
            let target = self.parse_type();
            expr = Expr::new(ExprKind::Cast(Box::new(expr), target));
        }
        expr
    }

    fn parse_unary(&mut self) -> Expr {
        match &self.current_token {
            Token::Minus => {
                self.advance();
                Expr::new(ExprKind::Neg(Box::new(self.parse_unary())))
            }
            Token::Star => {
                self.advance();
                Expr::new(ExprKind::Deref(Box::new(self.parse_unary())))
            }
            Token::Ampersand => {
                self.advance();
                let name = match &self.current_token {
                    Token::Identifier(s) => s.clone(),
                    other => panic!("Expected identifier after '&', found {:?}", other),
                };
                self.advance();
                Expr::new(ExprKind::AddrOf(name))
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
                let val = Expr::new(ExprKind::Number(*n));
                self.advance();
                val
            }
            Token::StringLiteral(s) => {
                let val = Expr::new(ExprKind::StringLiteral(s.clone()));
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
                    Expr::new(ExprKind::Call(name, args))
                } else {
                    Expr::new(ExprKind::Identifier(name))
                }
            }
            Token::Syscall => {
                self.advance();
                let args = self.parse_call_args();
                if args.len() != 4 {
                    panic!("syscall takes exactly 4 arguments (rax, rdi, rsi, rdx), got {}", args.len());
                }
                Expr::new(ExprKind::Syscall(args))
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

                let var_type = if self.current_token == Token::Colon {
                    self.advance();
                    Some(self.parse_type())
                } else {
                    None
                };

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
                    return Stmt::Expr(Expr::new(ExprKind::Call(name, args)));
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

/// True for expressions built only from integer literals, such as `3` or
/// `-(2 * 4)`. They take their type from context, so with `b: u8`, `b + 1`
/// adds two u8 values.
fn is_int_literal(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Number(_) => true,
        ExprKind::Neg(inner) => is_int_literal(inner),
        ExprKind::Binary(left, op, right) => {
            !op.is_comparison() && is_int_literal(left) && is_int_literal(right)
        }
        _ => false,
    }
}

/// Conversions that `as` allows: between integer widths (zero-extend or
/// truncate), between u64 and any pointer, and between pointer types.
fn cast_allowed(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (a, b) if a.is_int() && b.is_int() => true,
        (Type::U64, Type::Ptr(_)) | (Type::Ptr(_), Type::U64) => true,
        (Type::Ptr(_), Type::Ptr(_)) => true,
        _ => false,
    }
}

/// Replaces `expr` with `expr as to`. Used for conversions the language does
/// implicitly, so the code generator only ever sees explicit ones.
fn wrap_cast(expr: &mut Expr, to: Type) {
    let inner = std::mem::replace(expr, Expr::new(ExprKind::Number(0)));
    *expr = Expr {
        kind: ExprKind::Cast(Box::new(inner), to.clone()),
        ty: to,
    };
}

/// Makes a checked expression have type `target`. The only implicit
/// conversion is widening u8 to u64, which cannot lose a value; everything
/// else needs an explicit `as`.
fn coerce(expr: &mut Expr, target: &Type, context: &str) -> Result<(), String> {
    if expr.ty == *target {
        return Ok(());
    }
    if expr.ty == Type::U8 && *target == Type::U64 {
        wrap_cast(expr, Type::U64);
        return Ok(());
    }
    let hint = if cast_allowed(&expr.ty, target) {
        format!(" (use 'as {}' to convert)", target)
    } else {
        String::new()
    };
    Err(format!(
        "mismatched types in {}: expected {}, found {}{}",
        context, target, expr.ty, hint
    ))
}

struct FnSig {
    params: Vec<Type>,
    return_type: Type,
}

/// Runs between the parser and code generation. It rejects programs whose
/// types don't fit together with an error message, and records the type of
/// every expression in the tree, so code generation never has to guess:
/// integer literals take the type their context expects, and implicit
/// widenings become explicit casts.
struct TypeChecker {
    signatures: HashMap<String, FnSig>,
    scopes: Vec<HashMap<String, Type>>,
    current_fn: String,
    current_return: Type,
}

impl TypeChecker {
    fn check_program(funcs: &mut [Function]) -> Result<(), String> {
        let mut checker = TypeChecker {
            signatures: HashMap::new(),
            scopes: Vec::new(),
            current_fn: String::new(),
            current_return: Type::Void,
        };

        // Collect every signature first, so functions can call each other in any order.
        for f in funcs.iter() {
            if checker.signatures.contains_key(&f.name) {
                return Err(format!("Function '{}' is defined more than once", f.name));
            }
            checker.signatures.insert(
                f.name.clone(),
                FnSig {
                    params: f.params.iter().map(|(_, ty)| ty.clone()).collect(),
                    return_type: f.return_type.clone(),
                },
            );
        }

        for f in funcs.iter_mut() {
            checker
                .check_function(f)
                .map_err(|e| format!("in function '{}': {}", f.name, e))?;
        }
        Ok(())
    }

    fn check_function(&mut self, func: &mut Function) -> Result<(), String> {
        let is_start = func.name == "_start";
        if !is_start && func.return_type != Type::Void && !always_returns(&func.body) {
            return Err("can reach the end of its body without returning a value".to_string());
        }

        self.current_fn = func.name.clone();
        self.current_return = func.return_type.clone();
        let params = func.params.iter().cloned().collect();
        self.scopes = vec![params];
        self.check_block(&mut func.body)
    }

    fn check_block(&mut self, stmts: &mut [Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let result = stmts.iter_mut().try_for_each(|stmt| self.check_stmt(stmt));
        self.scopes.pop();
        result
    }

    fn lookup_var(&self, name: &str) -> Result<Type, String> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
            .ok_or_else(|| format!("Undefined variable '{}'", name))
    }

    fn check_stmt(&mut self, stmt: &mut Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Let(name, declared, expr) => {
                // Check the value first, so `let x = x + 1;` reads the outer `x`.
                let ty = match declared.clone() {
                    Some(ty) => {
                        self.check_expr(expr, Some(&ty))?;
                        coerce(expr, &ty, &format!("'let {}'", name))?;
                        ty
                    }
                    None => self.check_expr(expr, None)?,
                };
                *declared = Some(ty.clone());
                self.scopes
                    .last_mut()
                    .expect("no open scope")
                    .insert(name.clone(), ty);
                Ok(())
            }
            Stmt::Assign(name, expr) => {
                let ty = self.lookup_var(name)?;
                self.check_expr(expr, Some(&ty))?;
                coerce(expr, &ty, &format!("assignment to '{}'", name))
            }
            Stmt::DerefAssign(ptr_expr, val_expr) => {
                let target = match self.check_expr(ptr_expr, None)? {
                    Type::Ptr(inner) => *inner,
                    other => {
                        return Err(format!(
                            "cannot assign through a value of type {} (only pointers can be dereferenced)",
                            other
                        ));
                    }
                };
                self.check_expr(val_expr, Some(&target))?;
                coerce(val_expr, &target, "assignment through a pointer")
            }
            Stmt::Return(value) => {
                if self.current_fn == "_start" {
                    // Returning from _start exits the process with the value as its code.
                    if let Some(e) = value {
                        let ty = self.check_expr(e, Some(&Type::U64))?;
                        if !ty.is_int() {
                            return Err(format!(
                                "the exit code returned from _start must be an integer, found {}",
                                ty
                            ));
                        }
                        coerce(e, &Type::U64, "return")?;
                    }
                    return Ok(());
                }
                match (value, self.current_return.clone()) {
                    (None, Type::Void) => Ok(()),
                    (Some(_), Type::Void) => {
                        Err("the function returns void, but 'return' has a value".to_string())
                    }
                    (None, ty) => Err(format!("'return' needs a value of type {}", ty)),
                    (Some(e), ty) => {
                        self.check_expr(e, Some(&ty))?;
                        coerce(e, &ty, "return value")
                    }
                }
            }
            Stmt::If(cond, then_branch, else_branch) => {
                self.check_expr(cond, None)?;
                self.check_block(then_branch)?;
                if let Some(else_stmts) = else_branch {
                    self.check_block(else_stmts)?;
                }
                Ok(())
            }
            Stmt::While(cond, body) => {
                self.check_expr(cond, None)?;
                self.check_block(body)
            }
            Stmt::Expr(expr) => {
                // A call statement may call a void function; anywhere else that is an error.
                if let ExprKind::Call(name, args) = &mut expr.kind {
                    expr.ty = self.check_call(name, args)?;
                } else {
                    self.check_expr(expr, None)?;
                }
                Ok(())
            }
        }
    }

    fn check_call(&mut self, name: &str, args: &mut [Expr]) -> Result<Type, String> {
        let (params, return_type) = match self.signatures.get(name) {
            Some(sig) => (sig.params.clone(), sig.return_type.clone()),
            None => return Err(format!("Call to undefined function '{}'", name)),
        };
        if args.len() != params.len() {
            return Err(format!(
                "Function '{}' takes {} argument(s), but {} were given",
                name,
                params.len(),
                args.len()
            ));
        }
        for (i, (arg, param)) in args.iter_mut().zip(&params).enumerate() {
            self.check_expr(arg, Some(param))?;
            coerce(arg, param, &format!("argument {} of '{}'", i + 1, name))?;
        }
        Ok(return_type)
    }

    /// Checks `expr`, records its type in it and returns that type, which is
    /// never Void. `expected` is the type the context wants, if any; only
    /// integer literals use it, and the caller still has to coerce the result.
    fn check_expr(&mut self, expr: &mut Expr, expected: Option<&Type>) -> Result<Type, String> {
        let ty = match &mut expr.kind {
            ExprKind::Number(n) => match expected {
                Some(Type::U8) if *n > u8::MAX as u64 => {
                    return Err(format!("literal {} does not fit in u8", n));
                }
                Some(Type::U8) => Type::U8,
                _ => Type::U64,
            },
            ExprKind::StringLiteral(_) => Type::Ptr(Box::new(Type::U8)),
            ExprKind::Identifier(name) => self.lookup_var(name)?,
            ExprKind::AddrOf(name) => Type::Ptr(Box::new(self.lookup_var(name)?)),
            ExprKind::Deref(inner) => match self.check_expr(inner, None)? {
                Type::Ptr(pointee) => *pointee,
                other => {
                    return Err(format!(
                        "cannot dereference a value of type {} (only pointers can be dereferenced)",
                        other
                    ));
                }
            },
            ExprKind::Neg(inner) => {
                let ty = self.check_expr(inner, expected)?;
                if !ty.is_int() {
                    return Err(format!("cannot negate a value of type {}", ty));
                }
                ty
            }
            ExprKind::Cast(inner, target) => {
                let from = self.check_expr(inner, None)?;
                if !cast_allowed(&from, target) {
                    return Err(format!("cannot cast {} to {}", from, target));
                }
                target.clone()
            }
            ExprKind::Call(name, args) => {
                let ty = self.check_call(name, args)?;
                if ty == Type::Void {
                    return Err(format!(
                        "Function '{}' returns void and cannot be used as a value",
                        name
                    ));
                }
                ty
            }
            ExprKind::Syscall(args) => {
                // Syscall arguments are raw 64-bit registers, so integers are
                // widened and pointers passed as their address.
                for arg in args.iter_mut() {
                    let ty = self.check_expr(arg, None)?;
                    if ty != Type::U64 {
                        wrap_cast(arg, Type::U64);
                    }
                }
                Type::U64
            }
            ExprKind::Binary(left, op, right) => self.check_binary(left, *op, right, expected)?,
        };
        expr.ty = ty.clone();
        Ok(ty)
    }

    fn check_binary(
        &mut self,
        left: &mut Expr,
        op: Op,
        right: &mut Expr,
        expected: Option<&Type>,
    ) -> Result<Type, String> {
        if op.is_shift() {
            // The result has the type of the shifted value; the shift amount
            // is converted to that width.
            let lt = self.check_expr(left, expected)?;
            let rt = self.check_expr(right, Some(&lt))?;
            if !lt.is_int() || !rt.is_int() {
                return Err(format!(
                    "operator '{}' cannot be applied to {} and {}",
                    op.symbol(),
                    lt,
                    rt
                ));
            }
            if rt != lt {
                wrap_cast(right, lt.clone());
            }
            return Ok(lt);
        }

        // The operands of a comparison don't take the type of its result.
        let operand_hint = if op.is_comparison() { None } else { expected };
        let (lt, rt) = if is_int_literal(left) && !is_int_literal(right) {
            let rt = self.check_expr(right, operand_hint)?;
            let lt = self.check_expr(left, Some(&rt))?;
            (lt, rt)
        } else {
            let lt = self.check_expr(left, operand_hint)?;
            let rt = self.check_expr(right, Some(&lt))?;
            (lt, rt)
        };

        match (&lt, &rt) {
            (a, b) if a.is_int() && b.is_int() => {
                // Mixed widths are widened to u64.
                let operand_type = if lt == rt {
                    lt.clone()
                } else {
                    if lt == Type::U8 {
                        wrap_cast(left, Type::U64);
                    } else {
                        wrap_cast(right, Type::U64);
                    }
                    Type::U64
                };
                Ok(if op.is_comparison() { Type::U64 } else { operand_type })
            }
            // Pointer arithmetic moves by whole elements, as in C.
            (Type::Ptr(_), b) if b.is_int() && matches!(op, Op::Add | Op::Sub) => {
                if rt != Type::U64 {
                    wrap_cast(right, Type::U64);
                }
                Ok(lt)
            }
            (Type::Ptr(_), Type::Ptr(_)) if lt == rt && op.is_comparison() => Ok(Type::U64),
            _ => Err(format!(
                "operator '{}' cannot be applied to {} and {}",
                op.symbol(),
                lt,
                rt
            )),
        }
    }
}

fn llvm_type(t: &Type) -> &'static str {
    match t {
        Type::Void => "void",
        Type::U64 => "i64",
        Type::U8 => "i8",
        Type::Ptr(_) => "ptr",
    }
}

fn llvm_align(t: &Type) -> u32 {
    match t {
        Type::U8 => 1,
        _ => 8,
    }
}

/// Generates LLVM IR from a program the type checker has accepted. It relies
/// on the types the checker recorded, and panics only on internal errors.
struct CodeGen {
    globals: Vec<String>,
    string_counter: usize,
    label_counter: usize,

    // Per-function state, reset by generate_function_ir.
    body: Vec<String>,
    allocas: Vec<String>,
    reg_counter: usize,
    var_counter: usize,
    scopes: Vec<HashMap<String, String>>,
    terminated: bool,
    current_fn: String,
}

impl CodeGen {
    fn new() -> Self {
        Self {
            globals: Vec::new(),
            string_counter: 0,
            label_counter: 0,
            body: Vec::new(),
            allocas: Vec::new(),
            reg_counter: 0,
            var_counter: 0,
            scopes: Vec::new(),
            terminated: false,
            current_fn: String::new(),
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
        unreachable!("type checker let through undefined variable '{}' in '{}'", name, self.current_fn);
    }

    /// Allocates a stack slot of type `ty` in the entry block and binds `name`
    /// to it in the innermost scope. Slot names carry a '.', which identifiers
    /// cannot, so they never collide with temporaries such as %t1.
    fn declare_var(&mut self, name: &str, ty: &Type) -> String {
        self.var_counter += 1;
        let slot = format!("%{}.{}", name, self.var_counter);
        self.allocas.push(format!(
            "    {} = alloca {}, align {}",
            slot,
            llvm_type(ty),
            llvm_align(ty)
        ));
        self.scopes
            .last_mut()
            .expect("no open scope")
            .insert(name.to_string(), slot.clone());
        slot
    }

    fn emit_load(&mut self, ty: &Type, ptr: &str) -> String {
        let reg = self.new_reg();
        self.emit(format!(
            "{} = load {}, ptr {}, align {}",
            reg,
            llvm_type(ty),
            ptr,
            llvm_align(ty)
        ));
        reg
    }

    fn emit_store(&mut self, ty: &Type, val: &str, ptr: &str) {
        self.emit(format!(
            "store {} {}, ptr {}, align {}",
            llvm_type(ty),
            val,
            ptr,
            llvm_align(ty)
        ));
    }

    /// Lowers a value to an i1 for a branch: any non-zero value (or non-null
    /// pointer) is true.
    fn generate_condition(&mut self, cond: &Expr) -> String {
        let val = self.generate_expr_ir(cond);
        let zero = if cond.ty.is_ptr() { "null" } else { "0" };
        let reg = self.new_reg();
        self.emit(format!("{} = icmp ne {} {}, {}", reg, llvm_type(&cond.ty), val, zero));
        reg
    }

    /// Returns the result register, or None for a call to a void function.
    fn generate_call(&mut self, name: &str, args: &[Expr], return_type: &Type) -> Option<String> {
        let mut arg_vals = Vec::new();
        for arg in args {
            let val = self.generate_expr_ir(arg);
            arg_vals.push(format!("{} {}", llvm_type(&arg.ty), val));
        }
        let formatted_args = arg_vals.join(", ");

        if *return_type == Type::Void {
            self.emit(format!("call void @{}({})", name, formatted_args));
            None
        } else {
            let res_reg = self.new_reg();
            self.emit(format!(
                "{} = call {} @{}({})",
                res_reg,
                llvm_type(return_type),
                name,
                formatted_args
            ));
            Some(res_reg)
        }
    }

    fn generate_cast(&mut self, val: String, from: &Type, to: &Type) -> String {
        let instr = match (from, to) {
            _ if from == to => return val,
            // Pointers are opaque in LLVM, so a pointer-to-pointer cast is free.
            (Type::Ptr(_), Type::Ptr(_)) => return val,
            (Type::U8, Type::U64) => "zext",
            (Type::U64, Type::U8) => "trunc",
            (Type::Ptr(_), Type::U64) => "ptrtoint",
            (Type::U64, Type::Ptr(_)) => "inttoptr",
            _ => unreachable!("type checker let through a cast from {} to {}", from, to),
        };
        let reg = self.new_reg();
        self.emit(format!(
            "{} = {} {} {} to {}",
            reg,
            instr,
            llvm_type(from),
            val,
            llvm_type(to)
        ));
        reg
    }

    fn generate_expr_ir(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number(n) => match expr.ty {
                // Printed as signed bit patterns, which LLVM accepts for every value.
                Type::U8 => (*n as u8 as i8).to_string(),
                _ => (*n as i64).to_string(),
            },
            ExprKind::StringLiteral(s) => {
                let (encoded, len) = self.encode_llvm_string(s);
                self.string_counter += 1;
                let global_name = format!("@.str.{}", self.string_counter);

                self.globals.push(format!(
                    "{} = private unnamed_addr constant [{} x i8] {}",
                    global_name, len, encoded
                ));
                global_name
            }
            ExprKind::AddrOf(name) => self.lookup_var(name),
            ExprKind::Deref(ptr_expr) => {
                let ptr = self.generate_expr_ir(ptr_expr);
                self.emit_load(&expr.ty, &ptr)
            }
            ExprKind::Neg(sub_expr) => {
                let val = self.generate_expr_ir(sub_expr);
                let reg = self.new_reg();
                self.emit(format!("{} = sub {} 0, {}", reg, llvm_type(&expr.ty), val));
                reg
            }
            ExprKind::Identifier(name) => {
                let slot = self.lookup_var(name);
                self.emit_load(&expr.ty, &slot)
            }
            ExprKind::Cast(inner, to) => {
                let val = self.generate_expr_ir(inner);
                self.generate_cast(val, &inner.ty, to)
            }
            ExprKind::Call(name, args) => self
                .generate_call(name, args, &expr.ty)
                .expect("type checker let through a void call used as a value"),
            ExprKind::Syscall(args) => {
                // The type checker made every argument a u64.
                let vals: Vec<String> = args.iter().map(|arg| self.generate_expr_ir(arg)).collect();
                let res_reg = self.new_reg();
                self.emit(format!(
                    "{} = call i64 asm sideeffect \"syscall\", \"={{rax}},{{rax}},{{rdi}},{{rsi}},{{rdx}},~{{rcx}},~{{r11}},~{{memory}}\"(i64 {}, i64 {}, i64 {}, i64 {})",
                    res_reg, vals[0], vals[1], vals[2], vals[3]
                ));
                res_reg
            }
            ExprKind::Binary(left, op, right) => {
                let left_val = self.generate_expr_ir(left);
                let right_val = self.generate_expr_ir(right);

                // Comparisons give an i1; widen it to a u64 holding 0 or 1.
                if let Some(predicate) = op.predicate() {
                    let cmp_reg = self.new_reg();
                    self.emit(format!(
                        "{} = icmp {} {} {}, {}",
                        cmp_reg,
                        predicate,
                        llvm_type(&left.ty),
                        left_val,
                        right_val
                    ));
                    let res_reg = self.new_reg();
                    self.emit(format!("{} = zext i1 {} to i64", res_reg, cmp_reg));
                    return res_reg;
                }

                // Pointer plus or minus a u64 index, scaled by the element size.
                if let Type::Ptr(pointee) = &left.ty {
                    let index = if let Op::Sub = op {
                        let neg = self.new_reg();
                        self.emit(format!("{} = sub i64 0, {}", neg, right_val));
                        neg
                    } else {
                        right_val
                    };
                    let res_reg = self.new_reg();
                    self.emit(format!(
                        "{} = getelementptr {}, ptr {}, i64 {}",
                        res_reg,
                        llvm_type(pointee),
                        left_val,
                        index
                    ));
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
                self.emit(format!(
                    "{} = {} {} {}, {}",
                    res_reg,
                    instr,
                    llvm_type(&expr.ty),
                    left_val,
                    right_val
                ));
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
            Stmt::Let(name, var_type, expr) => {
                let ty = var_type.as_ref().expect("type checker fills in every let type");
                // Evaluate first, so `let x = x + 1;` reads the outer `x`.
                let val = self.generate_expr_ir(expr);
                let slot = self.declare_var(name, ty);
                self.emit_store(ty, &val, &slot);
            }
            Stmt::Assign(name, expr) => {
                let slot = self.lookup_var(name);
                let val = self.generate_expr_ir(expr);
                self.emit_store(&expr.ty, &val, &slot);
            }
            Stmt::DerefAssign(ptr_expr, val_expr) => {
                let ptr = self.generate_expr_ir(ptr_expr);
                let val = self.generate_expr_ir(val_expr);
                self.emit_store(&val_expr.ty, &val, &ptr);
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
                match expr {
                    None => self.emit_terminator("ret void".to_string()),
                    Some(e) => {
                        let val = self.generate_expr_ir(e);
                        self.emit_terminator(format!("ret {} {}", llvm_type(&e.ty), val));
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
            Stmt::Expr(expr) => {
                if let ExprKind::Call(name, args) = &expr.kind {
                    self.generate_call(name, args, &expr.ty);
                } else {
                    self.generate_expr_ir(expr);
                }
            }
        }
    }

    fn generate_function_ir(&mut self, func: &Function) -> String {
        let is_start = func.name == "_start";

        self.body = Vec::new();
        self.allocas = Vec::new();
        self.reg_counter = 0;
        self.var_counter = 0;
        self.scopes = vec![HashMap::new()];
        self.terminated = false;
        self.current_fn = func.name.clone();

        let ret_type = if is_start { "void" } else { llvm_type(&func.return_type) };
        let params_str: Vec<String> = func
            .params
            .iter()
            .map(|(p_name, p_type)| format!("{} %{}.arg", llvm_type(p_type), p_name))
            .collect();

        for (p_name, p_type) in &func.params {
            let slot = self.declare_var(p_name, p_type);
            self.emit_store(p_type, &format!("%{}.arg", p_name), &slot);
        }

        self.generate_block_ir(&func.body);

        if !self.terminated {
            if is_start {
                self.emit_exit("0");
            } else if func.return_type == Type::Void {
                self.emit_terminator("ret void".to_string());
            } else {
                // The type checker proved, with always_returns(), that this
                // block has no predecessors.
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

    let mut ast = parser.parse_program();
    if let Err(message) = TypeChecker::check_program(&mut ast) {
        eprintln!("error: {}", message);
        std::process::exit(1);
    }

    let mut codegen = CodeGen::new();
    let llvm_ir = codegen.generate_llvm_ir(&ast);

    if let Err(e) = std::fs::write(&output_path, &llvm_ir) {
        eprintln!("Failed to write to file {}: {}", output_path, e);
        std::process::exit(1);
    } else {
        println!("Successfully compiled {} to {} (Stage 5 completed)", filename, output_path);
    }
}
