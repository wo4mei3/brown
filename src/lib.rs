pub mod tokens;
pub mod ast;
pub mod lexer;
pub mod parser;
pub mod semantic;
pub mod codegen;

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CompileError {
    LexerError(String),
    ParseError(String),
    SemanticError(String),
    CodegenError(String),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CompileError::LexerError(msg) => write!(f, "Lexer error: {}", msg),
            CompileError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            CompileError::SemanticError(msg) => write!(f, "Semantic error: {}", msg),
            CompileError::CodegenError(msg) => write!(f, "Codegen error: {}", msg),
        }
    }
}

impl Error for CompileError {}

pub struct Compiler {
    source: String,
}

impl Compiler {
    pub fn new(source: String) -> Self {
        Compiler { source }
    }

    pub fn compile(&self) -> Result<String, CompileError> {
        // Step 1: Lexing
        let tokens = lexer::lex(&self.source)?;

        // Step 2: Parsing
        let ast = parser::parse(tokens)?;

        // Step 3: Semantic Analysis
        semantic::analyze(&ast)?;

        // Step 4: Code Generation
        let code = codegen::generate(&ast)?;

        Ok(code)
    }
}
