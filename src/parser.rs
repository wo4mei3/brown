use crate::ast::*;
use crate::tokens::{Token, TokenType};
use crate::CompileError;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current_token(&self) -> &Token {
        self.tokens.get(self.pos)
            .unwrap_or_else(|| &self.tokens[self.tokens.len() - 1])
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn consume(&mut self, expected: TokenType) -> Result<(), CompileError> {
        if std::mem::discriminant(&self.current_token().token_type) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(CompileError::ParseError(format!(
                "Expected {:?}, got {:?}",
                expected, self.current_token().token_type
            )))
        }
    }

    fn skip_newlines(&mut self) {
        while self.current_token().token_type == TokenType::Newline {
            self.advance();
        }
    }

    fn parse_type(&mut self) -> Result<Type, CompileError> {
        // Parse prefix modifiers: [5]*[3]**i32
        // We parse from left to right and build the type structure
        let mut modifiers = Vec::new(); // Vec<TypeModifier>

        #[derive(Clone)]
        enum TypeModifier {
            Array(usize),
            Pointer,
        }

        // Parse all leading modifiers (arrays and pointers in any order)
        loop {
            match &self.current_token().token_type {
                TokenType::LeftBracket => {
                    self.advance();
                    if let TokenType::Integer(size) = self.current_token().token_type {
                        let size = size as usize;
                        self.advance();
                        self.consume(TokenType::RightBracket)?;
                        modifiers.push(TypeModifier::Array(size));
                    } else {
                        return Err(CompileError::ParseError("Expected array size".to_string()));
                    }
                }
                TokenType::Star => {
                    self.advance();
                    modifiers.push(TypeModifier::Pointer);
                }
                _ => break,
            }
        }

        let mut base_type = match &self.current_token().token_type {
            TokenType::Int => {
                self.advance();
                Type::Int
            }
            TokenType::Float => {
                self.advance();
                Type::Float
            }
            TokenType::Bool => {
                self.advance();
                Type::Bool
            }
            TokenType::Char => {
                self.advance();
                Type::Char
            }
            TokenType::String => {
                self.advance();
                Type::String
            }
            TokenType::Void => {
                self.advance();
                Type::Void
            }
            TokenType::Identifier(name) => {
                let name = name.clone();
                self.advance();
                Type::Custom(name)
            }
            _ => return Err(CompileError::ParseError("Expected type".to_string())),
        };

        // Apply modifiers in reverse order (right to left)
        for modifier in modifiers.iter().rev() {
            base_type = match modifier {
                TypeModifier::Array(size) => Type::Array(Box::new(base_type), *size),
                TypeModifier::Pointer => Type::Pointer(Box::new(base_type)),
            };
        }

        // Handle trailing pointers and arrays (for backward compatibility)
        loop {
            match &self.current_token().token_type {
                TokenType::Star => {
                    self.advance();
                    base_type = Type::Pointer(Box::new(base_type));
                }
                TokenType::LeftBracket => {
                    self.advance();
                    if let TokenType::Integer(size) = self.current_token().token_type {
                        let size = size as usize;
                        self.advance();
                        self.consume(TokenType::RightBracket)?;
                        base_type = Type::Array(Box::new(base_type), size);
                    } else {
                        return Err(CompileError::ParseError("Expected array size".to_string()));
                    }
                }
                _ => break,
            }
        }

        Ok(base_type)
    }


    fn parse_parameter(&mut self) -> Result<Parameter, CompileError> {
        let is_mutable = if self.current_token().token_type == TokenType::Mut {
            self.advance();
            true
        } else {
            false
        };

        let is_reference = if self.current_token().token_type == TokenType::BitAnd {
            self.advance();
            true
        } else {
            false
        };

        let name = match &self.current_token().token_type {
            TokenType::Identifier(n) => {
                let name = n.clone();
                self.advance();
                name
            }
            _ => return Err(CompileError::ParseError("Expected parameter name".to_string())),
        };

        self.consume(TokenType::Colon)?;
        let param_type = self.parse_type()?;

        Ok(Parameter {
            name,
            param_type,
            is_mutable,
            is_reference,
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, CompileError> {
        self.skip_newlines();

        match &self.current_token().token_type {
            TokenType::Let => self.parse_var_decl(false, false),
            TokenType::Const => self.parse_var_decl(true, false),
            TokenType::Fn => self.parse_func_decl(false),
            TokenType::Unsafe => {
                self.advance();
                self.consume(TokenType::Fn)?;
                self.parse_func_decl(true)
            }
            TokenType::Struct => self.parse_struct_decl(),
            TokenType::Enum => self.parse_enum_decl(),
            TokenType::If => self.parse_if(),
            TokenType::While => self.parse_while(),
            TokenType::For => self.parse_for(),
            TokenType::Return => self.parse_return(),
            TokenType::Break => {
                self.advance();
                self.consume(TokenType::Semicolon)?;
                Ok(Statement::Break)
            }
            TokenType::Continue => {
                self.advance();
                self.consume(TokenType::Semicolon)?;
                Ok(Statement::Continue)
            }
            TokenType::LeftBrace => self.parse_block(),
            _ => {
                let expr = self.parse_expression()?;
                self.consume(TokenType::Semicolon)?;
                Ok(Statement::Expression(expr))
            }
        }
    }

    fn parse_var_decl(&mut self, is_const: bool, _is_unsafe: bool) -> Result<Statement, CompileError> {
        if is_const {
            self.consume(TokenType::Const)?;
        } else {
            self.consume(TokenType::Let)?;
        }

        let is_mutable = if self.current_token().token_type == TokenType::Mut {
            self.advance();
            true
        } else {
            false
        };

        let name = match &self.current_token().token_type {
            TokenType::Identifier(n) => {
                let name = n.clone();
                self.advance();
                name
            }
            _ => return Err(CompileError::ParseError("Expected variable name".to_string())),
        };

        let var_type = if self.current_token().token_type == TokenType::Colon {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        let value = if self.current_token().token_type == TokenType::Assign {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.consume(TokenType::Semicolon)?;

        Ok(Statement::VarDecl {
            name,
            var_type,
            value,
            is_mutable,
            is_const,
        })
    }

    fn parse_func_decl(&mut self, is_unsafe: bool) -> Result<Statement, CompileError> {
        if !is_unsafe {
            self.consume(TokenType::Fn)?;
        }

        let name = match &self.current_token().token_type {
            TokenType::Identifier(n) => {
                let name = n.clone();
                self.advance();
                name
            }
            _ => return Err(CompileError::ParseError("Expected function name".to_string())),
        };

        self.consume(TokenType::LeftParen)?;

        let mut params = Vec::new();
        while self.current_token().token_type != TokenType::RightParen {
            params.push(self.parse_parameter()?);
            if self.current_token().token_type == TokenType::Comma {
                self.advance();
            }
        }

        self.consume(TokenType::RightParen)?;

        let return_type = if self.current_token().token_type == TokenType::Arrow {
            self.advance();
            self.parse_type()?
        } else {
            Type::Void
        };

        self.consume(TokenType::LeftBrace)?;
        let body = self.parse_block_body()?;
        self.consume(TokenType::RightBrace)?;

        Ok(Statement::FuncDecl {
            name,
            params,
            return_type,
            body,
            is_unsafe,
        })
    }

    fn parse_struct_decl(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::Struct)?;

        let name = match &self.current_token().token_type {
            TokenType::Identifier(n) => {
                let name = n.clone();
                self.advance();
                name
            }
            _ => return Err(CompileError::ParseError("Expected struct name".to_string())),
        };

        self.consume(TokenType::LeftBrace)?;

        let mut fields = Vec::new();
        while self.current_token().token_type != TokenType::RightBrace {
            let field_name = match &self.current_token().token_type {
                TokenType::Identifier(n) => {
                    let name = n.clone();
                    self.advance();
                    name
                }
                _ => return Err(CompileError::ParseError("Expected field name".to_string())),
            };

            self.consume(TokenType::Colon)?;
            let field_type = self.parse_type()?;
            fields.push((field_name, field_type));

            if self.current_token().token_type == TokenType::Comma {
                self.advance();
            }
        }

        self.consume(TokenType::RightBrace)?;

        Ok(Statement::StructDecl { name, fields })
    }

    fn parse_enum_decl(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::Enum)?;

        let name = match &self.current_token().token_type {
            TokenType::Identifier(n) => {
                let name = n.clone();
                self.advance();
                name
            }
            _ => return Err(CompileError::ParseError("Expected enum name".to_string())),
        };

        self.consume(TokenType::LeftBrace)?;

        let mut variants = Vec::new();
        while self.current_token().token_type != TokenType::RightBrace {
            let variant = match &self.current_token().token_type {
                TokenType::Identifier(v) => {
                    let name = v.clone();
                    self.advance();
                    name
                }
                _ => return Err(CompileError::ParseError("Expected variant name".to_string())),
            };

            variants.push(variant);

            if self.current_token().token_type == TokenType::Comma {
                self.advance();
            }
        }

        self.consume(TokenType::RightBrace)?;

        Ok(Statement::EnumDecl { name, variants })
    }

    fn parse_if(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::If)?;
        let condition = self.parse_expression()?;
        self.consume(TokenType::LeftBrace)?;
        let then_body = self.parse_block_body()?;
        self.consume(TokenType::RightBrace)?;

        let else_body = if self.current_token().token_type == TokenType::Else {
            self.advance();
            if self.current_token().token_type == TokenType::LeftBrace {
                self.advance();
                let body = self.parse_block_body()?;
                self.consume(TokenType::RightBrace)?;
                Some(body)
            } else if self.current_token().token_type == TokenType::If {
                let if_stmt = self.parse_if()?;
                Some(vec![if_stmt])
            } else {
                None
            }
        } else {
            None
        };

        Ok(Statement::If {
            condition,
            then_body,
            else_body,
        })
    }

    fn parse_while(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::While)?;
        let condition = self.parse_expression()?;
        self.consume(TokenType::LeftBrace)?;
        let body = self.parse_block_body()?;
        self.consume(TokenType::RightBrace)?;

        Ok(Statement::While { condition, body })
    }

    fn parse_for(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::For)?;
        self.consume(TokenType::LeftParen)?;

        let init = if self.current_token().token_type == TokenType::Semicolon {
            None
        } else {
            Some(Box::new(self.parse_statement()?))
        };

        let condition = if self.current_token().token_type == TokenType::Semicolon {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.consume(TokenType::Semicolon)?;

        let update = if self.current_token().token_type == TokenType::RightParen {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.consume(TokenType::RightParen)?;

        self.consume(TokenType::LeftBrace)?;
        let body = self.parse_block_body()?;
        self.consume(TokenType::RightBrace)?;

        Ok(Statement::For {
            init,
            condition,
            update,
            body,
        })
    }

    fn parse_return(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::Return)?;

        let value = if self.current_token().token_type == TokenType::Semicolon {
            None
        } else {
            Some(self.parse_expression()?)
        };

        self.consume(TokenType::Semicolon)?;

        Ok(Statement::Return(value))
    }

    fn parse_block(&mut self) -> Result<Statement, CompileError> {
        self.consume(TokenType::LeftBrace)?;
        let statements = self.parse_block_body()?;
        self.consume(TokenType::RightBrace)?;
        Ok(Statement::Block(statements))
    }

    fn parse_block_body(&mut self) -> Result<Vec<Statement>, CompileError> {
        let mut statements = Vec::new();

        while self.current_token().token_type != TokenType::RightBrace
            && self.current_token().token_type != TokenType::Eof
        {
            self.skip_newlines();
            if self.current_token().token_type == TokenType::RightBrace {
                break;
            }
            statements.push(self.parse_statement()?);
        }

        Ok(statements)
    }

    fn parse_expression(&mut self) -> Result<Expression, CompileError> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expression, CompileError> {
        let expr = self.parse_or()?;

        if self.current_token().token_type == TokenType::Assign {
            self.advance();
            let value = self.parse_assignment()?;
            Ok(Expression::Assignment {
                target: Box::new(expr),
                value: Box::new(value),
            })
        } else {
            Ok(expr)
        }
    }

    fn parse_or(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_and()?;

        while self.current_token().token_type == TokenType::Or {
            self.advance();
            let right = self.parse_and()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op: BinaryOp::LogicalOr,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_equality()?;

        while self.current_token().token_type == TokenType::And {
            self.advance();
            let right = self.parse_equality()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op: BinaryOp::LogicalAnd,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_relational()?;

        loop {
            let op = match &self.current_token().token_type {
                TokenType::Eq => BinaryOp::Equal,
                TokenType::NotEq => BinaryOp::NotEqual,
                _ => break,
            };

            self.advance();
            let right = self.parse_relational()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_relational(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_bitwise()?;

        loop {
            let op = match &self.current_token().token_type {
                TokenType::Lt => BinaryOp::Less,
                TokenType::Gt => BinaryOp::Greater,
                TokenType::LtEq => BinaryOp::LessEqual,
                TokenType::GtEq => BinaryOp::GreaterEqual,
                _ => break,
            };

            self.advance();
            let right = self.parse_bitwise()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_bitwise(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_additive()?;

        loop {
            let op = match &self.current_token().token_type {
                TokenType::BitAnd => BinaryOp::BitwiseAnd,
                TokenType::BitOr => BinaryOp::BitwiseOr,
                TokenType::BitXor => BinaryOp::BitwiseXor,
                TokenType::LeftShift => BinaryOp::LeftShift,
                TokenType::RightShift => BinaryOp::RightShift,
                _ => break,
            };

            self.advance();
            let right = self.parse_additive()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_additive(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_multiplicative()?;

        loop {
            let op = match &self.current_token().token_type {
                TokenType::Plus => BinaryOp::Add,
                TokenType::Minus => BinaryOp::Subtract,
                _ => break,
            };

            self.advance();
            let right = self.parse_multiplicative()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_multiplicative(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_unary()?;

        loop {
            let op = match &self.current_token().token_type {
                TokenType::Star => BinaryOp::Multiply,
                TokenType::Slash => BinaryOp::Divide,
                TokenType::Percent => BinaryOp::Modulo,
                _ => break,
            };

            self.advance();
            let right = self.parse_unary()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expression, CompileError> {
        match &self.current_token().token_type {
            TokenType::Not => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                })
            }
            TokenType::BitNot => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::BitwiseNot,
                    operand: Box::new(operand),
                })
            }
            TokenType::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Minus,
                    operand: Box::new(operand),
                })
            }
            TokenType::Plus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Plus,
                    operand: Box::new(operand),
                })
            }
            TokenType::Star => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Dereference,
                    operand: Box::new(operand),
                })
            }
            TokenType::BitAnd => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Reference,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_primary()?;

        loop {
            match &self.current_token().token_type {
                TokenType::LeftParen => {
                    self.advance();
                    let mut args = Vec::new();
                    while self.current_token().token_type != TokenType::RightParen {
                        args.push(self.parse_expression()?);
                        if self.current_token().token_type == TokenType::Comma {
                            self.advance();
                        }
                    }
                    self.consume(TokenType::RightParen)?;
                    expr = Expression::Call {
                        func: Box::new(expr),
                        args,
                    };
                }
                TokenType::Dot => {
                    self.advance();
                    let field = match &self.current_token().token_type {
                        TokenType::Identifier(f) => {
                            let name = f.clone();
                            self.advance();
                            name
                        }
                        _ => return Err(CompileError::ParseError("Expected field name".to_string())),
                    };
                    expr = Expression::FieldAccess {
                        object: Box::new(expr),
                        field,
                    };
                }
                TokenType::LeftBracket => {
                    self.advance();
                    let index = self.parse_expression()?;
                    self.consume(TokenType::RightBracket)?;
                    expr = Expression::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                TokenType::As => {
                    self.advance();
                    let target_type = self.parse_type()?;
                    expr = Expression::Cast {
                        expr: Box::new(expr),
                        target_type,
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expression, CompileError> {
        match &self.current_token().token_type.clone() {
            TokenType::Integer(n) => {
                let val = *n;
                self.advance();
                Ok(Expression::Literal(Literal::Integer(val)))
            }
            TokenType::Float64(f) => {
                let val = *f;
                self.advance();
                Ok(Expression::Literal(Literal::Float(val)))
            }
            TokenType::True => {
                self.advance();
                Ok(Expression::Literal(Literal::Bool(true)))
            }
            TokenType::False => {
                self.advance();
                Ok(Expression::Literal(Literal::Bool(false)))
            }
            TokenType::CharLiteral(c) => {
                let val = *c;
                self.advance();
                Ok(Expression::Literal(Literal::Char(val)))
            }
            TokenType::StringLiteral(s) => {
                let val = s.clone();
                self.advance();
                Ok(Expression::Literal(Literal::String(val)))
            }
            TokenType::Null => {
                self.advance();
                Ok(Expression::Literal(Literal::Null))
            }
            TokenType::Identifier(name) => {
                let name = name.clone();
                self.advance();
                Ok(Expression::Identifier(name))
            }
            TokenType::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.consume(TokenType::RightParen)?;
                Ok(expr)
            }
            TokenType::LeftBracket => {
                self.advance();
                let mut elements = Vec::new();
                while self.current_token().token_type != TokenType::RightBracket {
                    elements.push(self.parse_expression()?);
                    if self.current_token().token_type == TokenType::Comma {
                        self.advance();
                    }
                }
                self.consume(TokenType::RightBracket)?;
                Ok(Expression::Array(elements))
            }
            TokenType::Malloc => {
                self.advance();
                self.consume(TokenType::LeftParen)?;
                let alloc_type = self.parse_type()?;
                self.consume(TokenType::RightParen)?;
                Ok(Expression::Allocate(Box::new(alloc_type)))
            }
            TokenType::Free => {
                self.advance();
                self.consume(TokenType::LeftParen)?;
                let ptr = self.parse_expression()?;
                self.consume(TokenType::RightParen)?;
                Ok(Expression::Deallocate(Box::new(ptr)))
            }
            _ => Err(CompileError::ParseError(format!(
                "Unexpected token: {:?}",
                self.current_token().token_type
            ))),
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, CompileError> {
    let mut parser = Parser::new(tokens);
    let mut items = Vec::new();

    while parser.current_token().token_type != TokenType::Eof {
        parser.skip_newlines();
        if parser.current_token().token_type == TokenType::Eof {
            break;
        }
        items.push(parser.parse_statement()?);
    }

    Ok(Program { items })
}
