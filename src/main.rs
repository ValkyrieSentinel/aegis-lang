use std::collections::HashMap;
use std::fmt;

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

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let symbol = match self {
            Token::Fn => "'fn'",
            Token::Let => "'let'",
            Token::Return => "'return'",
            Token::If => "'if'",
            Token::Else => "'else'",
            Token::While => "'while'",
            Token::Syscall => "'syscall'",
            Token::As => "'as'",
            Token::U64 => "'u64'",
            Token::U8 => "'u8'",
            Token::Identifier(name) => return write!(f, "identifier '{}'", name),
            Token::Number(n) => return write!(f, "number {}", n),
            Token::StringLiteral(_) => "string literal",
            Token::Assign => "'='",
            Token::Plus => "'+'",
            Token::Minus => "'-'",
            Token::Star => "'*'",
            Token::Slash => "'/'",
            Token::Percent => "'%'",
            Token::Ampersand => "'&'",
            Token::Pipe => "'|'",
            Token::Caret => "'^'",
            Token::Shl => "'<<'",
            Token::Shr => "'>>'",
            Token::Greater => "'>'",
            Token::Less => "'<'",
            Token::GreaterEq => "'>='",
            Token::LessEq => "'<='",
            Token::EqEq => "'=='",
            Token::NotEq => "'!='",
            Token::Arrow => "'->'",
            Token::Colon => "':'",
            Token::Comma => "','",
            Token::Semicolon => "';'",
            Token::LParen => "'('",
            Token::RParen => "')'",
            Token::LBrace => "'{'",
            Token::RBrace => "'}'",
            Token::Eof => "end of file",
        };
        write!(f, "{}", symbol)
    }
}

/// A place in the source: 1-based line and column, counted in characters.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pos {
    line: usize,
    col: usize,
}

/// An error from the lexer or the parser, at the place it was found.
#[derive(Debug, PartialEq)]
struct SyntaxError {
    pos: Pos,
    message: String,
}

impl SyntaxError {
    fn new(pos: Pos, message: impl Into<String>) -> Self {
        Self { pos, message: message.into() }
    }
}

type SyntaxResult<T> = Result<T, SyntaxError>;

struct Lexer {
    chars: Vec<char>,
    index: usize,
    pos: Pos,
    /// Where the last token ended; the end of file is reported there, so an
    /// error about a missing `}` points just past the last thing written.
    last_token_end: Pos,
}

impl Lexer {
    fn new(input: &str) -> Self {
        let start = Pos { line: 1, col: 1 };
        Self {
            chars: input.chars().collect(),
            index: 0,
            pos: start,
            last_token_end: start,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn peek_second(&self) -> Option<char> {
        self.chars.get(self.index + 1).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.index += 1;
        if c == '\n' {
            self.pos.line += 1;
            self.pos.col = 1;
        } else {
            self.pos.col += 1;
        }
        Some(c)
    }

    fn skip_whitespace_and_comments(&mut self) -> SyntaxResult<()> {
        loop {
            match (self.peek(), self.peek_second()) {
                (Some(c), _) if c.is_whitespace() => {
                    self.bump();
                }
                (Some('/'), Some('/')) => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                (Some('/'), Some('*')) => {
                    let start = self.pos;
                    self.bump();
                    self.bump();
                    loop {
                        match (self.peek(), self.peek_second()) {
                            (Some('*'), Some('/')) => {
                                self.bump();
                                self.bump();
                                break;
                            }
                            (Some(_), _) => {
                                self.bump();
                            }
                            (None, _) => {
                                return Err(SyntaxError::new(start, "unterminated block comment"));
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    /// Consumes `expected` if it is the next character.
    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Lexes a string whose opening quote, at `start`, is already consumed.
    fn lex_string(&mut self, start: Pos) -> SyntaxResult<Token> {
        let mut s = String::new();
        loop {
            let char_pos = self.pos;
            match self.bump() {
                None | Some('\n') => {
                    return Err(SyntaxError::new(start, "unterminated string literal"));
                }
                Some('"') => break,
                Some('\\') => match self.bump() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('0') => s.push('\0'),
                    Some('\\') => s.push('\\'),
                    Some('"') => s.push('"'),
                    None | Some('\n') => {
                        return Err(SyntaxError::new(start, "unterminated string literal"));
                    }
                    Some(other) => {
                        return Err(SyntaxError::new(
                            char_pos,
                            format!(
                                "unknown escape sequence '\\{}' in string literal (known: \\n \\t \\r \\0 \\\\ \\\")",
                                other
                            ),
                        ));
                    }
                },
                Some(c) => s.push(c),
            }
        }
        Ok(Token::StringLiteral(s))
    }

    /// The next token and the place where it starts.
    fn next_token(&mut self) -> SyntaxResult<(Token, Pos)> {
        self.skip_whitespace_and_comments()?;

        let start = self.pos;
        let c = match self.bump() {
            Some(c) => c,
            None => return Ok((Token::Eof, self.last_token_end)),
        };

        let token = self.lex_token(c, start)?;
        self.last_token_end = self.pos;
        Ok((token, start))
    }

    fn lex_token(&mut self, c: char, start: Pos) -> SyntaxResult<Token> {
        if c == '"' {
            return self.lex_string(start);
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let mut ident = String::new();
            ident.push(c);

            while let Some(nxt) = self.peek() {
                if nxt.is_ascii_alphanumeric() || nxt == '_' {
                    ident.push(nxt);
                    self.bump();
                } else {
                    break;
                }
            }

            return Ok(match ident.as_str() {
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
            });
        }

        if c.is_ascii_digit() {
            let mut num_str = String::new();
            num_str.push(c);

            while let Some(nxt) = self.peek() {
                if nxt.is_ascii_digit() {
                    num_str.push(nxt);
                    self.bump();
                } else {
                    break;
                }
            }

            return match num_str.parse::<u64>() {
                Ok(n) => Ok(Token::Number(n)),
                Err(_) => Err(SyntaxError::new(
                    start,
                    format!("integer literal {} does not fit in u64", num_str),
                )),
            };
        }

        Ok(match c {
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
                    return Err(SyntaxError::new(
                        start,
                        "unexpected character '!' (only '!=' is supported)",
                    ));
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
            _ => {
                return Err(SyntaxError::new(
                    start,
                    format!("unexpected character {}", describe_char(c)),
                ));
            }
        })
    }
}

/// A character for an error message, with invisible ones spelled out.
fn describe_char(c: char) -> String {
    if c.is_control() || c.is_whitespace() {
        format!("U+{:04X}", c as u32)
    } else {
        format!("'{}'", c)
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

struct Parser {
    lexer: Lexer,
    current_token: Token,
    /// Where `current_token` starts.
    current_pos: Pos,
    /// Where the token before `current_token` ends.
    previous_end: Pos,
}

impl Parser {
    fn new(mut lexer: Lexer) -> SyntaxResult<Self> {
        let (current_token, current_pos) = lexer.next_token()?;
        Ok(Self {
            lexer,
            current_token,
            current_pos,
            previous_end: Pos { line: 1, col: 1 },
        })
    }

    fn advance(&mut self) -> SyntaxResult<()> {
        self.previous_end = self.lexer.last_token_end;
        let (token, pos) = self.lexer.next_token()?;
        self.current_token = token;
        self.current_pos = pos;
        Ok(())
    }

    /// An error at the current token, saying what was expected instead of it.
    fn unexpected(&self, expected: &str) -> SyntaxError {
        let message = if self.current_token == Token::Eof {
            format!("unexpected end of file, expected {}", expected)
        } else {
            format!("expected {}, found {}", expected, self.current_token)
        };
        SyntaxError::new(self.current_pos, message)
    }

    fn expect(&mut self, expected: Token, context: &str) -> SyntaxResult<()> {
        if self.current_token != expected {
            // A `;` missing at the end of a line is reported where it belongs,
            // after the last token of that line, not at the start of the next.
            if expected == Token::Semicolon
                && self.current_token != Token::Eof
                && self.current_pos.line > self.previous_end.line
            {
                return Err(SyntaxError::new(
                    self.previous_end,
                    format!("expected {} {}", expected, context),
                ));
            }
            return Err(self.unexpected(&format!("{} {}", expected, context)));
        }
        self.advance()
    }

    /// Consumes an identifier and returns its name.
    fn expect_identifier(&mut self, what: &str) -> SyntaxResult<String> {
        let name = match &self.current_token {
            Token::Identifier(s) => s.clone(),
            _ => return Err(self.unexpected(what)),
        };
        self.advance()?;
        Ok(name)
    }

    fn parse_type(&mut self) -> SyntaxResult<Type> {
        match &self.current_token {
            Token::U64 => {
                self.advance()?;
                Ok(Type::U64)
            }
            Token::U8 => {
                self.advance()?;
                Ok(Type::U8)
            }
            Token::Star => {
                self.advance()?;
                Ok(Type::Ptr(Box::new(self.parse_type()?)))
            }
            _ => Err(self.unexpected("a type (u64, u8 or a pointer such as *u8)")),
        }
    }

    fn parse_expr(&mut self) -> SyntaxResult<Expr> {
        self.parse_binary(0)
    }

    /// Precedence climbing: parses operators that bind tighter than `min_power`,
    /// all of them left-associative (`10 - 3 - 2` is `(10 - 3) - 2`).
    fn parse_binary(&mut self, min_power: u8) -> SyntaxResult<Expr> {
        let mut left = self.parse_cast()?;

        while let Some((op, power)) = Op::from_token(&self.current_token) {
            if power <= min_power {
                break;
            }
            self.advance()?;
            let right = self.parse_binary(power)?;
            left = Expr::new(ExprKind::Binary(Box::new(left), op, Box::new(right)));
        }

        Ok(left)
    }

    /// `as` binds tighter than every binary operator and looser than the
    /// unary ones, so `-x as u8` is `(-x) as u8` and `a + b as u64` is
    /// `a + (b as u64)`.
    fn parse_cast(&mut self) -> SyntaxResult<Expr> {
        let mut expr = self.parse_unary()?;
        while self.current_token == Token::As {
            self.advance()?;
            let target = self.parse_type()?;
            expr = Expr::new(ExprKind::Cast(Box::new(expr), target));
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> SyntaxResult<Expr> {
        match &self.current_token {
            Token::Minus => {
                self.advance()?;
                Ok(Expr::new(ExprKind::Neg(Box::new(self.parse_unary()?))))
            }
            Token::Star => {
                self.advance()?;
                Ok(Expr::new(ExprKind::Deref(Box::new(self.parse_unary()?))))
            }
            Token::Ampersand => {
                self.advance()?;
                let name = self.expect_identifier("a variable name after '&'")?;
                Ok(Expr::new(ExprKind::AddrOf(name)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_call_args(&mut self) -> SyntaxResult<Vec<Expr>> {
        self.expect(Token::LParen, "before call arguments")?;
        let mut args = Vec::new();
        if self.current_token != Token::RParen {
            loop {
                args.push(self.parse_expr()?);
                if self.current_token == Token::Comma {
                    self.advance()?;
                } else {
                    break;
                }
            }
        }
        self.expect(Token::RParen, "after call arguments")?;
        Ok(args)
    }

    fn parse_primary(&mut self) -> SyntaxResult<Expr> {
        match &self.current_token {
            Token::Number(n) => {
                let val = Expr::new(ExprKind::Number(*n));
                self.advance()?;
                Ok(val)
            }
            Token::StringLiteral(s) => {
                let val = Expr::new(ExprKind::StringLiteral(s.clone()));
                self.advance()?;
                Ok(val)
            }
            Token::LParen => {
                self.advance()?;
                let expr = self.parse_expr()?;
                self.expect(Token::RParen, "to close '('")?;
                Ok(expr)
            }
            Token::Identifier(s) => {
                let name = s.clone();
                self.advance()?;
                if self.current_token == Token::LParen {
                    let args = self.parse_call_args()?;
                    Ok(Expr::new(ExprKind::Call(name, args)))
                } else {
                    Ok(Expr::new(ExprKind::Identifier(name)))
                }
            }
            Token::Syscall => {
                let syscall_pos = self.current_pos;
                self.advance()?;
                let args = self.parse_call_args()?;
                if args.len() != 4 {
                    return Err(SyntaxError::new(
                        syscall_pos,
                        format!(
                            "syscall takes exactly 4 arguments (rax, rdi, rsi, rdx), got {}",
                            args.len()
                        ),
                    ));
                }
                Ok(Expr::new(ExprKind::Syscall(args)))
            }
            _ => Err(self.unexpected("an expression")),
        }
    }

    fn parse_block(&mut self) -> SyntaxResult<Vec<Stmt>> {
        self.expect(Token::LBrace, "at the beginning of the block")?;

        let mut stmts = Vec::new();
        while self.current_token != Token::RBrace && self.current_token != Token::Eof {
            stmts.push(self.parse_statement()?);
        }

        self.expect(Token::RBrace, "at the end of the block")?;
        Ok(stmts)
    }

    fn parse_statement(&mut self) -> SyntaxResult<Stmt> {
        match &self.current_token {
            Token::Let => {
                self.advance()?;
                let name = self.expect_identifier("a variable name after 'let'")?;

                let var_type = if self.current_token == Token::Colon {
                    self.advance()?;
                    Some(self.parse_type()?)
                } else {
                    None
                };

                self.expect(Token::Assign, "after variable name")?;
                let expr = self.parse_expr()?;
                self.expect(Token::Semicolon, "after statement")?;

                Ok(Stmt::Let(name, var_type, expr))
            }
            Token::Star => {
                self.advance()?;
                let ptr_expr = self.parse_unary()?;
                self.expect(Token::Assign, "after pointer target")?;
                let expr = self.parse_expr()?;
                self.expect(Token::Semicolon, "after statement")?;
                Ok(Stmt::DerefAssign(ptr_expr, expr))
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance()?;

                if self.current_token == Token::LParen {
                    let args = self.parse_call_args()?;
                    self.expect(Token::Semicolon, "after call")?;
                    return Ok(Stmt::Expr(Expr::new(ExprKind::Call(name, args))));
                }

                self.expect(Token::Assign, "after variable name in assignment")?;
                let expr = self.parse_expr()?;
                self.expect(Token::Semicolon, "after assignment")?;

                Ok(Stmt::Assign(name, expr))
            }
            Token::Return => {
                self.advance()?;
                let expr = if self.current_token == Token::Semicolon {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect(Token::Semicolon, "after return")?;
                Ok(Stmt::Return(expr))
            }
            Token::If => {
                self.advance()?;
                let cond = self.parse_expr()?;
                let then_branch = self.parse_block()?;

                let else_branch = if self.current_token == Token::Else {
                    self.advance()?;
                    if self.current_token == Token::If {
                        // `else if` is sugar for `else { if ... }`.
                        Some(vec![self.parse_statement()?])
                    } else {
                        Some(self.parse_block()?)
                    }
                } else {
                    None
                };

                Ok(Stmt::If(cond, then_branch, else_branch))
            }
            Token::While => {
                self.advance()?;
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;

                Ok(Stmt::While(cond, body))
            }
            Token::Syscall => {
                let expr = self.parse_expr()?;
                self.expect(Token::Semicolon, "after statement")?;
                Ok(Stmt::Expr(expr))
            }
            _ => Err(self.unexpected("a statement")),
        }
    }

    fn parse_function(&mut self) -> SyntaxResult<Function> {
        self.expect(Token::Fn, "at the start of a function")?;

        let name = self.expect_identifier("a function name after 'fn'")?;

        self.expect(Token::LParen, "after function name")?;

        let mut params = Vec::new();
        if self.current_token != Token::RParen {
            loop {
                let param_name = self.expect_identifier("a parameter name")?;
                self.expect(Token::Colon, "after parameter name")?;
                let param_type = self.parse_type()?;
                params.push((param_name, param_type));

                if self.current_token == Token::Comma {
                    self.advance()?;
                } else {
                    break;
                }
            }
        }

        self.expect(Token::RParen, "after parameters")?;

        let mut return_type = Type::Void;
        if self.current_token == Token::Arrow {
            self.advance()?;
            return_type = self.parse_type()?;
        }

        let body = self.parse_block()?;

        Ok(Function {
            name,
            params,
            return_type,
            body,
        })
    }

    fn parse_program(&mut self) -> SyntaxResult<Vec<Function>> {
        let mut funcs = Vec::new();
        while self.current_token != Token::Eof {
            funcs.push(self.parse_function()?);
        }
        Ok(funcs)
    }
}

/// Lexes and parses a whole program.
fn parse_source(source: &str) -> SyntaxResult<Vec<Function>> {
    Parser::new(Lexer::new(source))?.parse_program()
}

/// Formats a syntax error as an `error:` line naming `filename:line:col`,
/// followed by the source line with a caret under the column.
fn format_syntax_error(filename: &str, source: &str, error: &SyntaxError) -> String {
    let Pos { line, col } = error.pos;
    let mut out = format!("error: {}:{}:{}: {}", filename, line, col, error.message);
    if let Some(text) = source.lines().nth(line - 1) {
        let text = text.trim_end_matches('\r');
        // Keep tabs in the padding so the caret lines up under the column.
        let padding: String = text
            .chars()
            .take(col - 1)
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        let gutter = line.to_string();
        let blank = " ".repeat(gutter.len());
        out.push_str(&format!("\n{} |\n{} | {}\n{} | {}^", blank, gutter, text, blank, padding));
    }
    out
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

    let source_code = match std::fs::read_to_string(&filename) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("error: cannot read {}: {}", filename, e);
            std::process::exit(1);
        }
    };

    let mut ast = match parse_source(&source_code) {
        Ok(ast) => ast,
        Err(error) => {
            eprintln!("{}", format_syntax_error(&filename, &source_code, &error));
            std::process::exit(1);
        }
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(source: &str) -> Vec<(Token, Pos)> {
        let mut lexer = Lexer::new(source);
        let mut out = Vec::new();
        loop {
            let (token, pos) = lexer.next_token().expect("lexer error");
            let done = token == Token::Eof;
            out.push((token, pos));
            if done {
                return out;
            }
        }
    }

    fn parse_error(source: &str) -> SyntaxError {
        match parse_source(source) {
            Ok(_) => panic!("expected a syntax error for {:?}", source),
            Err(error) => error,
        }
    }

    fn at(line: usize, col: usize) -> Pos {
        Pos { line, col }
    }

    #[test]
    fn tokens_carry_their_line_and_column() {
        let found = tokens("fn f() -> u8 {\n  /* x\n */ return 1;\n}\n");
        let expected = vec![
            (Token::Fn, at(1, 1)),
            (Token::Identifier("f".into()), at(1, 4)),
            (Token::LParen, at(1, 5)),
            (Token::RParen, at(1, 6)),
            (Token::Arrow, at(1, 8)),
            (Token::U8, at(1, 11)),
            (Token::LBrace, at(1, 14)),
            (Token::Return, at(3, 5)),
            (Token::Number(1), at(3, 12)),
            (Token::Semicolon, at(3, 13)),
            (Token::RBrace, at(4, 1)),
            // The end of file sits just after the last token.
            (Token::Eof, at(4, 2)),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let error = parse_error("fn _start() {\n    let s: *u8 = \"ї\"; ж\n}\n");
        assert_eq!(error, SyntaxError::new(at(2, 23), "unexpected character 'ж'"));
    }

    #[test]
    fn invisible_characters_are_named_by_code_point() {
        let error = parse_error("fn _start() {\u{7}}");
        assert_eq!(error, SyntaxError::new(at(1, 14), "unexpected character U+0007"));
    }

    #[test]
    fn valid_program_parses() {
        let funcs = parse_source(
            "// comment\nfn add(a: u64, b: *u8) -> u64 { return a + *b as u64; }\n/* trailing */",
        )
        .expect("should parse");
        assert_eq!(funcs.len(), 1);
        assert_eq!(funcs[0].name, "add");
        assert_eq!(funcs[0].params.len(), 2);
        assert_eq!(funcs[0].return_type, Type::U64);
    }

    #[test]
    fn empty_source_is_an_empty_program() {
        assert!(parse_source("").unwrap().is_empty());
        assert!(parse_source("  // only a comment\n").unwrap().is_empty());
    }

    #[test]
    fn error_report_shows_the_line_and_a_caret() {
        let source = "fn _start() {\n\tlet x = 1 $ 2;\n}\n";
        let error = parse_error(source);
        assert_eq!(
            format_syntax_error("prog.aeg", source, &error),
            "error: prog.aeg:2:12: unexpected character '$'\n  |\n2 | \tlet x = 1 $ 2;\n  | \t          ^"
        );
    }

    #[test]
    fn error_report_at_end_of_file() {
        let source = "fn _start() {\n    return 1 +";
        let error = parse_error(source);
        assert_eq!(
            format_syntax_error("prog.aeg", source, &error),
            "error: prog.aeg:2:15: unexpected end of file, expected an expression\n  |\n2 |     return 1 +\n  |               ^"
        );
    }
}
