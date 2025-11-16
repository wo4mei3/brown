#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Keywords
    Fn,
    Let,
    Const,
    If,
    Else,
    While,
    For,
    Return,
    Break,
    Continue,
    Struct,
    Enum,
    Match,
    Impl,
    Pub,
    Mut,
    Ref,
    Unsafe,
    Static,
    Type,
    Void,
    Int,
    Float,
    Bool,
    Char,
    String,
    True,
    False,
    Null,
    As,
    Malloc,
    Free,

    // Identifiers and Literals
    Identifier(String),
    Integer(i64),
    Float64(f64),
    StringLiteral(String),
    CharLiteral(char),

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Assign,
    PlusAssign,
    MinusAssign,
    StarAssign,
    SlashAssign,
    Eq,        // ==
    NotEq,     // !=
    Lt,        // <
    Gt,        // >
    LtEq,      // <=
    GtEq,      // >=
    And,       // &&
    Or,        // ||
    Not,       // !
    BitAnd,    // &
    BitOr,     // |
    BitXor,    // ^
    BitNot,    // ~
    LeftShift, // <<
    RightShift, // >>
    Question,  // ?
    Colon,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Semicolon,
    Comma,
    Dot,
    Arrow,      // ->
    DoubleColon, // ::
    Ellipsis,   // ...

    // Special
    Eof,
    Newline,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(token_type: TokenType, line: usize, column: usize) -> Self {
        Token {
            token_type,
            line,
            column,
        }
    }
}
