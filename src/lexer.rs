use crate::tokens::{Token, TokenType};
use crate::CompileError;

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
        }
    }

    fn current_char(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn peek_char(&self, offset: usize) -> Option<char> {
        if self.pos + offset < self.input.len() {
            Some(self.input[self.pos + offset])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        if let Some(ch) = self.current_char() {
            self.pos += 1;
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn skip_comment(&mut self) {
        if self.current_char() == Some('/') && self.peek_char(1) == Some('/') {
            while let Some(ch) = self.current_char() {
                if ch == '\n' {
                    break;
                }
                self.advance();
            }
        }
    }

    fn read_number(&mut self) -> Result<TokenType, CompileError> {
        let start_pos = self.pos;
        let mut has_dot = false;

        while let Some(ch) = self.current_char() {
            if ch.is_ascii_digit() {
                self.advance();
            } else if ch == '.' && !has_dot && self.peek_char(1).map_or(false, |c| c.is_ascii_digit()) {
                has_dot = true;
                self.advance();
            } else {
                break;
            }
        }

        let num_str: String = self.input[start_pos..self.pos].iter().collect();

        if has_dot {
            num_str.parse::<f64>()
                .map(TokenType::Float64)
                .map_err(|_| CompileError::LexerError(format!("Invalid float: {}", num_str)))
        } else {
            num_str.parse::<i64>()
                .map(TokenType::Integer)
                .map_err(|_| CompileError::LexerError(format!("Invalid integer: {}", num_str)))
        }
    }

    fn read_identifier(&mut self) -> String {
        let start_pos = self.pos;

        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        self.input[start_pos..self.pos].iter().collect()
    }

    fn read_string(&mut self, quote: char) -> Result<String, CompileError> {
        self.advance(); // Skip opening quote
        let mut result = String::new();

        while let Some(ch) = self.current_char() {
            if ch == quote {
                self.advance();
                return Ok(result);
            } else if ch == '\\' {
                self.advance();
                match self.current_char() {
                    Some('n') => result.push('\n'),
                    Some('t') => result.push('\t'),
                    Some('r') => result.push('\r'),
                    Some('\\') => result.push('\\'),
                    Some('"') => result.push('"'),
                    Some('\'') => result.push('\''),
                    Some(c) => result.push(c),
                    None => return Err(CompileError::LexerError("Unexpected end of string".to_string())),
                }
                self.advance();
            } else {
                result.push(ch);
                self.advance();
            }
        }

        Err(CompileError::LexerError("Unterminated string".to_string()))
    }

    fn read_char(&mut self) -> Result<char, CompileError> {
        self.advance(); // Skip opening quote
        let ch = self.current_char()
            .ok_or_else(|| CompileError::LexerError("Unexpected end of char".to_string()))?;

        if ch == '\\' {
            self.advance();
            let escaped = match self.current_char() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('\\') => '\\',
                Some('\'') => '\'',
                Some(c) => c,
                None => return Err(CompileError::LexerError("Unexpected end of char".to_string())),
            };
            self.advance();
            if self.current_char() != Some('\'') {
                return Err(CompileError::LexerError("Unterminated char".to_string()));
            }
            self.advance();
            Ok(escaped)
        } else {
            self.advance();
            if self.current_char() != Some('\'') {
                return Err(CompileError::LexerError("Unterminated char".to_string()));
            }
            self.advance();
            Ok(ch)
        }
    }

    fn keyword_or_identifier(&self, word: &str) -> TokenType {
        match word {
            "fn" => TokenType::Fn,
            "let" => TokenType::Let,
            "const" => TokenType::Const,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            "for" => TokenType::For,
            "return" => TokenType::Return,
            "break" => TokenType::Break,
            "continue" => TokenType::Continue,
            "struct" => TokenType::Struct,
            "enum" => TokenType::Enum,
            "match" => TokenType::Match,
            "impl" => TokenType::Impl,
            "pub" => TokenType::Pub,
            "mut" => TokenType::Mut,
            "ref" => TokenType::Ref,
            "unsafe" => TokenType::Unsafe,
            "static" => TokenType::Static,
            "type" => TokenType::Type,
            "void" => TokenType::Void,
            "i32" | "i64" | "i16" | "i8" => TokenType::Int,
            "f32" | "f64" => TokenType::Float,
            "bool" => TokenType::Bool,
            "char" => TokenType::Char,
            "str" => TokenType::String,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "null" => TokenType::Null,
            "as" => TokenType::As,
            "malloc" => TokenType::Malloc,
            "free" => TokenType::Free,
            _ => TokenType::Identifier(word.to_string()),
        }
    }

    pub fn next_token(&mut self) -> Result<Token, CompileError> {
        loop {
            self.skip_whitespace();

            if self.current_char() == Some('/') && self.peek_char(1) == Some('/') {
                self.skip_comment();
                continue;
            }

            break;
        }

        let line = self.line;
        let column = self.column;

        let token_type = match self.current_char() {
            None => TokenType::Eof,
            Some('\n') => {
                self.advance();
                TokenType::Newline
            }
            Some('+') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::PlusAssign
                } else {
                    TokenType::Plus
                }
            }
            Some('-') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::MinusAssign
                } else if self.current_char() == Some('>') {
                    self.advance();
                    TokenType::Arrow
                } else {
                    TokenType::Minus
                }
            }
            Some('*') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::StarAssign
                } else {
                    TokenType::Star
                }
            }
            Some('/') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::SlashAssign
                } else {
                    TokenType::Slash
                }
            }
            Some('%') => {
                self.advance();
                TokenType::Percent
            }
            Some('=') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::Eq
                } else {
                    TokenType::Assign
                }
            }
            Some('!') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::NotEq
                } else {
                    TokenType::Not
                }
            }
            Some('<') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::LtEq
                } else if self.current_char() == Some('<') {
                    self.advance();
                    TokenType::LeftShift
                } else {
                    TokenType::Lt
                }
            }
            Some('>') => {
                self.advance();
                if self.current_char() == Some('=') {
                    self.advance();
                    TokenType::GtEq
                } else if self.current_char() == Some('>') {
                    self.advance();
                    TokenType::RightShift
                } else {
                    TokenType::Gt
                }
            }
            Some('&') => {
                self.advance();
                if self.current_char() == Some('&') {
                    self.advance();
                    TokenType::And
                } else {
                    TokenType::BitAnd
                }
            }
            Some('|') => {
                self.advance();
                if self.current_char() == Some('|') {
                    self.advance();
                    TokenType::Or
                } else {
                    TokenType::BitOr
                }
            }
            Some('^') => {
                self.advance();
                TokenType::BitXor
            }
            Some('~') => {
                self.advance();
                TokenType::BitNot
            }
            Some('?') => {
                self.advance();
                TokenType::Question
            }
            Some(':') => {
                self.advance();
                if self.current_char() == Some(':') {
                    self.advance();
                    TokenType::DoubleColon
                } else {
                    TokenType::Colon
                }
            }
            Some('(') => {
                self.advance();
                TokenType::LeftParen
            }
            Some(')') => {
                self.advance();
                TokenType::RightParen
            }
            Some('{') => {
                self.advance();
                TokenType::LeftBrace
            }
            Some('}') => {
                self.advance();
                TokenType::RightBrace
            }
            Some('[') => {
                self.advance();
                TokenType::LeftBracket
            }
            Some(']') => {
                self.advance();
                TokenType::RightBracket
            }
            Some(';') => {
                self.advance();
                TokenType::Semicolon
            }
            Some(',') => {
                self.advance();
                TokenType::Comma
            }
            Some('.') => {
                self.advance();
                if self.current_char() == Some('.') && self.peek_char(1) == Some('.') {
                    self.advance();
                    self.advance();
                    TokenType::Ellipsis
                } else {
                    TokenType::Dot
                }
            }
            Some('"') => {
                let s = self.read_string('"')?;
                TokenType::StringLiteral(s)
            }
            Some('\'') => {
                let c = self.read_char()?;
                TokenType::CharLiteral(c)
            }
            Some(ch) if ch.is_ascii_digit() => {
                self.read_number()?
            }
            Some(ch) if ch.is_alphabetic() || ch == '_' => {
                let ident = self.read_identifier();
                self.keyword_or_identifier(&ident)
            }
            Some(ch) => {
                return Err(CompileError::LexerError(format!(
                    "Unexpected character '{}' at line {}, column {}",
                    ch, line, column
                )));
            }
        };

        Ok(Token::new(token_type, line, column))
    }
}

pub fn lex(input: &str) -> Result<Vec<Token>, CompileError> {
    let mut lexer = Lexer::new(input);
    let mut tokens = Vec::new();

    loop {
        let token = lexer.next_token()?;
        let is_eof = token.token_type == TokenType::Eof;
        tokens.push(token);
        if is_eof {
            break;
        }
    }

    Ok(tokens)
}
