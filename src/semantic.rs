use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

pub struct SemanticAnalyzer {
    scopes: Vec<HashMap<String, Type>>,
    type_defs: HashMap<String, Type>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            scopes: vec![HashMap::new()],
            type_defs: HashMap::new(),
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare_variable(&mut self, name: String, var_type: Type) -> Result<(), CompileError> {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&name) {
                return Err(CompileError::SemanticError(format!(
                    "Variable '{}' already declared",
                    name
                )));
            }
            scope.insert(name, var_type);
            Ok(())
        } else {
            Err(CompileError::SemanticError("No scope available".to_string()))
        }
    }

    fn lookup_variable(&self, name: &str) -> Option<Type> {
        for scope in self.scopes.iter().rev() {
            if let Some(var_type) = scope.get(name) {
                return Some(var_type.clone());
            }
        }
        None
    }

    fn analyze_statement(&mut self, stmt: &Statement) -> Result<(), CompileError> {
        match stmt {
            Statement::Expression(expr) => {
                self.analyze_expression(expr)?;
            }
            Statement::VarDecl {
                name,
                var_type,
                value,
                ..
            } => {
                let inferred_type = if let Some(value_expr) = value {
                    self.infer_expression_type(value_expr)?
                } else if let Some(explicit_type) = var_type {
                    explicit_type.clone()
                } else {
                    return Err(CompileError::SemanticError(
                        "Cannot infer type without explicit type or initializer".to_string(),
                    ));
                };

                self.declare_variable(name.clone(), inferred_type)?;
            }
            Statement::FuncDecl {
                name,
                params,
                body,
                ..
            } => {
                self.declare_variable(
                    name.clone(),
                    Type::Custom(format!("fn_{}", name)),
                )?;

                self.push_scope();
                for param in params {
                    self.declare_variable(
                        param.name.clone(),
                        param.param_type.clone(),
                    )?;
                }

                for body_stmt in body {
                    self.analyze_statement(body_stmt)?;
                }

                self.pop_scope();
            }
            Statement::StructDecl { name, .. } => {
                self.type_defs.insert(name.clone(), Type::Custom(name.clone()));
            }
            Statement::EnumDecl { name, .. } => {
                self.type_defs.insert(name.clone(), Type::Custom(name.clone()));
            }
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                self.analyze_expression(condition)?;
                self.push_scope();
                for stmt in then_body {
                    self.analyze_statement(stmt)?;
                }
                self.pop_scope();

                if let Some(else_stmts) = else_body {
                    self.push_scope();
                    for stmt in else_stmts {
                        self.analyze_statement(stmt)?;
                    }
                    self.pop_scope();
                }
            }
            Statement::While { condition, body } => {
                self.analyze_expression(condition)?;
                self.push_scope();
                for stmt in body {
                    self.analyze_statement(stmt)?;
                }
                self.pop_scope();
            }
            Statement::For {
                init,
                condition,
                update,
                body,
            } => {
                self.push_scope();

                if let Some(init_stmt) = init {
                    self.analyze_statement(init_stmt)?;
                }

                if let Some(cond) = condition {
                    self.analyze_expression(cond)?;
                }

                if let Some(upd) = update {
                    self.analyze_expression(upd)?;
                }

                for stmt in body {
                    self.analyze_statement(stmt)?;
                }

                self.pop_scope();
            }
            Statement::Return(Some(expr)) => {
                self.analyze_expression(expr)?;
            }
            Statement::Return(None) => {}
            Statement::Break | Statement::Continue => {}
            Statement::Block(stmts) => {
                self.push_scope();
                for stmt in stmts {
                    self.analyze_statement(stmt)?;
                }
                self.pop_scope();
            }
        }

        Ok(())
    }

    fn analyze_expression(&mut self, expr: &Expression) -> Result<Type, CompileError> {
        match expr {
            Expression::Literal(lit) => self.analyze_literal(lit),
            Expression::Identifier(name) => {
                self.lookup_variable(name)
                    .ok_or_else(|| CompileError::SemanticError(format!(
                        "Undefined variable '{}'",
                        name
                    )))
            }
            Expression::Binary { left, op: _, right } => {
                let _left_type = self.analyze_expression(left)?;
                let _right_type = self.analyze_expression(right)?;
                Ok(Type::Bool) // Simplified: should check types match operation
            }
            Expression::Unary { operand, .. } => {
                self.analyze_expression(operand)
            }
            Expression::Call { func, args } => {
                self.analyze_expression(func)?;
                for arg in args {
                    self.analyze_expression(arg)?;
                }
                Ok(Type::Void) // Simplified
            }
            Expression::FieldAccess { object, .. } => {
                self.analyze_expression(object)
            }
            Expression::Index { object, index } => {
                let obj_type = self.analyze_expression(object)?;
                self.analyze_expression(index)?;
                match obj_type {
                    Type::Array(elem_type, _) => Ok(*elem_type),
                    Type::Pointer(elem_type) => Ok(*elem_type),
                    _ => Err(CompileError::SemanticError("Cannot index non-array/pointer".to_string())),
                }
            }
            Expression::Cast { expr, target_type } => {
                self.analyze_expression(expr)?;
                Ok(target_type.clone())
            }
            Expression::Assignment { target, value } => {
                self.analyze_expression(target)?;
                self.analyze_expression(value)
            }
            Expression::IfExpr {
                condition,
                then_expr,
                else_expr,
            } => {
                self.analyze_expression(condition)?;
                let then_type = self.analyze_expression(then_expr)?;
                if let Some(else_e) = else_expr {
                    let else_type = self.analyze_expression(else_e)?;
                    if then_type != else_type {
                        return Err(CompileError::SemanticError(
                            "If expression branches must have same type".to_string(),
                        ));
                    }
                }
                Ok(then_type)
            }
            Expression::Array(elements) => {
                if elements.is_empty() {
                    Ok(Type::Array(Box::new(Type::Void), 0))
                } else {
                    let elem_type = self.analyze_expression(&elements[0])?;
                    for elem in &elements[1..] {
                        let et = self.analyze_expression(elem)?;
                        if et != elem_type {
                            return Err(CompileError::SemanticError(
                                "Array elements must have same type".to_string(),
                            ));
                        }
                    }
                    Ok(Type::Array(Box::new(elem_type), elements.len()))
                }
            }
            Expression::StructLit { .. } => Ok(Type::Void), // Simplified
            Expression::Allocate(alloc_type) => {
                Ok(Type::Pointer(alloc_type.clone()))
            }
            Expression::Deallocate(expr) => {
                let _ = self.analyze_expression(expr)?;
                Ok(Type::Void)
            }
        }
    }

    fn infer_expression_type(&mut self, expr: &Expression) -> Result<Type, CompileError> {
        self.analyze_expression(expr)
    }

    fn analyze_literal(&self, lit: &Literal) -> Result<Type, CompileError> {
        Ok(match lit {
            Literal::Integer(_) => Type::Int,
            Literal::Float(_) => Type::Float,
            Literal::Bool(_) => Type::Bool,
            Literal::Char(_) => Type::Char,
            Literal::String(_) => Type::String,
            Literal::Null => Type::Void,
        })
    }
}

pub fn analyze(program: &Program) -> Result<(), CompileError> {
    let mut analyzer = SemanticAnalyzer::new();

    for item in &program.items {
        analyzer.analyze_statement(item)?;
    }

    Ok(())
}
