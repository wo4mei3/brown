use crate::ast::*;
use crate::CompileError;

pub struct CodeGenerator {
    output: String,
    indent_level: usize,
}

impl CodeGenerator {
    pub fn new() -> Self {
        CodeGenerator {
            output: String::new(),
            indent_level: 0,
        }
    }

    fn indent(&self) -> String {
        "    ".repeat(self.indent_level)
    }

    fn emit(&mut self, code: &str) {
        self.output.push_str(code);
    }

    fn emit_line(&mut self, code: &str) {
        self.output.push_str(&self.indent());
        self.output.push_str(code);
        self.output.push('\n');
    }

    fn generate_program(&mut self, program: &Program) -> Result<(), CompileError> {
        self.emit_line("#include <stdio.h>");
        self.emit_line("#include <stdlib.h>");
        self.emit_line("#include <stdint.h>");
        self.emit_line("#include <stdbool.h>");
        self.emit_line("");

        for item in &program.items {
            self.generate_statement(item)?;
        }

        Ok(())
    }

    fn generate_statement(&mut self, stmt: &Statement) -> Result<(), CompileError> {
        match stmt {
            Statement::Expression(expr) => {
                self.emit(&self.indent());
                self.generate_expression(expr)?;
                self.emit(";\n");
            }
            Statement::VarDecl {
                name,
                var_type,
                value,
                ..
            } => {
                self.emit(&self.indent());
                
                if let Some(t) = var_type {
                    // Use special declarator handling for complex types
                    let (base_type, declarator) = self.type_to_c_decl(t, name);
                    self.emit(&format!("{} {}", base_type, declarator));
                } else {
                    self.emit("int");
                    self.emit(&format!(" {}", name));
                }

                if let Some(val) = value {
                    self.emit(" = ");
                    self.generate_expression(val)?;
                }
                self.emit(";\n");
            }
            Statement::FuncDecl {
                name,
                params,
                return_type,
                body,
                is_unsafe: _,
            } => {
                self.emit(&self.indent());
                self.emit(&self.type_to_c(return_type));
                self.emit(&format!(" {}(", name));

                for (i, param) in params.iter().enumerate() {
                    if i > 0 {
                        self.emit(", ");
                    }
                    self.emit(&self.type_to_c(&param.param_type));
                    self.emit(&format!(" {}", param.name));
                }
                self.emit(") {\n");

                self.indent_level += 1;
                for body_stmt in body {
                    self.generate_statement(body_stmt)?;
                }
                self.indent_level -= 1;

                self.emit_line("}");
                self.emit_line("");
            }
            Statement::StructDecl { name, fields } => {
                self.emit_line(&format!("struct {} {{", name));
                self.indent_level += 1;
                for (field_name, field_type) in fields {
                    self.emit_line(&format!(
                        "{} {};",
                        self.type_to_c(field_type),
                        field_name
                    ));
                }
                self.indent_level -= 1;
                self.emit_line("};");
                self.emit_line("");
            }
            Statement::EnumDecl { name, variants } => {
                self.emit_line(&format!("enum {} {{", name));
                self.indent_level += 1;
                for (i, variant) in variants.iter().enumerate() {
                    if i < variants.len() - 1 {
                        self.emit_line(&format!("{},", variant));
                    } else {
                        self.emit_line(variant);
                    }
                }
                self.indent_level -= 1;
                self.emit_line("};");
                self.emit_line("");
            }
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                self.emit(&self.indent());
                self.emit("if (");
                self.generate_expression(condition)?;
                self.emit(") {\n");

                self.indent_level += 1;
                for s in then_body {
                    self.generate_statement(s)?;
                }
                self.indent_level -= 1;

                if let Some(else_stmts) = else_body {
                    self.emit_line("} else {");
                    self.indent_level += 1;
                    for s in else_stmts {
                        self.generate_statement(s)?;
                    }
                    self.indent_level -= 1;
                }

                self.emit_line("}");
            }
            Statement::While { condition, body } => {
                self.emit(&self.indent());
                self.emit("while (");
                self.generate_expression(condition)?;
                self.emit(") {\n");

                self.indent_level += 1;
                for s in body {
                    self.generate_statement(s)?;
                }
                self.indent_level -= 1;

                self.emit_line("}");
            }
            Statement::For {
                init,
                condition,
                update,
                body,
            } => {
                self.emit(&self.indent());
                self.emit("for (");

                if let Some(init_stmt) = init {
                    match &**init_stmt {
                        Statement::VarDecl { name, var_type, value, .. } => {
                            if let Some(t) = var_type {
                                self.emit(&self.type_to_c(t));
                            } else {
                                self.emit("int");
                            }
                            self.emit(&format!(" {}", name));
                            if let Some(val) = value {
                                self.emit(" = ");
                                self.generate_expression(val)?;
                            }
                        }
                        _ => {
                            self.generate_expression(&Expression::Literal(Literal::Null))?;
                        }
                    }
                }

                self.emit("; ");

                if let Some(cond) = condition {
                    self.generate_expression(cond)?;
                }

                self.emit("; ");

                if let Some(upd) = update {
                    self.generate_expression(upd)?;
                }

                self.emit(") {\n");

                self.indent_level += 1;
                for s in body {
                    self.generate_statement(s)?;
                }
                self.indent_level -= 1;

                self.emit_line("}");
            }
            Statement::Return(Some(expr)) => {
                self.emit(&self.indent());
                self.emit("return ");
                self.generate_expression(expr)?;
                self.emit(";\n");
            }
            Statement::Return(None) => {
                self.emit_line("return;");
            }
            Statement::Break => {
                self.emit_line("break;");
            }
            Statement::Continue => {
                self.emit_line("continue;");
            }
            Statement::Block(stmts) => {
                self.emit_line("{");
                self.indent_level += 1;
                for s in stmts {
                    self.generate_statement(s)?;
                }
                self.indent_level -= 1;
                self.emit_line("}");
            }
        }

        Ok(())
    }

    fn generate_expression(&mut self, expr: &Expression) -> Result<(), CompileError> {
        match expr {
            Expression::Literal(lit) => {
                match lit {
                    Literal::Integer(n) => self.emit(&n.to_string()),
                    Literal::Float(f) => self.emit(&f.to_string()),
                    Literal::Bool(b) => self.emit(if *b { "true" } else { "false" }),
                    Literal::Char(c) => self.emit(&format!("'{}'", c)),
                    Literal::String(s) => self.emit(&format!("\"{}\"", s)),
                    Literal::Null => self.emit("NULL"),
                }
            }
            Expression::Identifier(name) => {
                self.emit(name);
            }
            Expression::Binary { left, op, right } => {
                self.emit("(");
                self.generate_expression(left)?;
                self.emit(&format!(" {} ", self.binary_op_to_c(op)));
                self.generate_expression(right)?;
                self.emit(")");
            }
            Expression::Unary { op, operand } => {
                self.emit(&self.unary_op_to_c(op));
                self.emit("(");
                self.generate_expression(operand)?;
                self.emit(")");
            }
            Expression::Call { func, args } => {
                self.generate_expression(func)?;
                self.emit("(");
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        self.emit(", ");
                    }
                    self.generate_expression(arg)?;
                }
                self.emit(")");
            }
            Expression::FieldAccess { object, field } => {
                self.generate_expression(object)?;
                self.emit(&format!(".{}", field));
            }
            Expression::Index { object, index } => {
                self.generate_expression(object)?;
                self.emit("[");
                self.generate_expression(index)?;
                self.emit("]");
            }
            Expression::Cast { expr, target_type } => {
                self.emit("((");
                self.emit(&self.type_to_c(target_type));
                self.emit(")");
                self.generate_expression(expr)?;
                self.emit(")");
            }
            Expression::Assignment { target, value } => {
                self.generate_expression(target)?;
                self.emit(" = ");
                self.generate_expression(value)?;
            }
            Expression::IfExpr {
                condition,
                then_expr,
                else_expr,
            } => {
                self.emit("(");
                self.generate_expression(condition)?;
                self.emit(" ? ");
                self.generate_expression(then_expr)?;
                self.emit(" : ");
                if let Some(else_e) = else_expr {
                    self.generate_expression(else_e)?;
                } else {
                    self.emit("0");
                }
                self.emit(")");
            }
            Expression::Array(elements) => {
                self.emit("{");
                for (i, elem) in elements.iter().enumerate() {
                    if i > 0 {
                        self.emit(", ");
                    }
                    self.generate_expression(elem)?;
                }
                self.emit("}");
            }
            Expression::StructLit { struct_name, fields } => {
                self.emit(&format!("(struct {} {{", struct_name));
                let mut first = true;
                for (field_name, value) in fields {
                    if !first {
                        self.emit(", ");
                    }
                    self.emit(&format!(".{} = ", field_name));
                    self.generate_expression(value)?;
                    first = false;
                }
                self.emit("})");
            }
            Expression::Allocate(alloc_type) => {
                self.emit("malloc(sizeof(");
                self.emit(&self.type_to_c(alloc_type));
                self.emit("))");
            }
            Expression::Deallocate(expr) => {
                self.emit("free(");
                self.generate_expression(expr)?;
                self.emit(")");
            }
        }

        Ok(())
    }

    fn type_to_c(&self, ty: &Type) -> String {
        match ty {
            Type::Int => "int".to_string(),
            Type::Float => "double".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Char => "char".to_string(),
            Type::String => "char*".to_string(),
            Type::Void => "void".to_string(),
            Type::Pointer(inner) => format!("{}*", self.type_to_c(inner)),
            Type::Array(inner, size) => format!("{}[{}]", self.type_to_c(inner), size),
            Type::Struct(name) => format!("struct {}", name),
            Type::Enum(name) => format!("enum {}", name),
            Type::Function(_, _) => "void*".to_string(), // Function pointers are complex
            Type::Custom(name) => name.clone(),
        }
    }

    // Get the base type and declarator parts for proper C declaration
    // Handles complex cases like: *[5]i32 -> int (*name)[5], [5]*i32 -> int *name[5]
    fn type_to_c_decl(&self, ty: &Type, var_name: &str) -> (String, String) {
        match ty {
            Type::Array(inner, size) => {
                match inner.as_ref() {
                    Type::Pointer(_) => {
                        // Array of pointers: [4]*i32 -> int *arr[4]
                        // We need to get the full type for the pointer
                        let ptr_type_str = self.type_to_c(inner);
                        // ptr_type_str is like "int*"
                        // Extract base type (int) and build declarator
                        let stars_count = ptr_type_str.chars().rev().take_while(|c| *c == '*').count();
                        let base_type = &ptr_type_str[0..ptr_type_str.len() - stars_count];
                        
                        let mut declarator = String::new();
                        for _ in 0..stars_count {
                            declarator.push('*');
                        }
                        declarator.push_str(var_name);
                        declarator.push('[');
                        declarator.push_str(&size.to_string());
                        declarator.push(']');
                        
                        (base_type.to_string(), declarator)
                    }
                    _ => {
                        // Regular array: [5]i32 -> int arr[5]
                        let (base_type, _) = self.type_to_c_decl(inner, "");
                        (base_type, format!("{}[{}]", var_name, size))
                    }
                }
            }
            Type::Pointer(inner) => {
                match inner.as_ref() {
                    Type::Array(_, _) => {
                        // Special case: pointer to array needs (*name)
                        // Recursively get what's inside the array
                        let (base_type, _) = self.type_to_c_decl(inner, "");
                        
                        // Extract array size
                        if let Type::Array(_, arr_size) = inner.as_ref() {
                            // For *[size]type, generate (*name)[size]
                            (base_type, format!("(*{})[{}]", var_name, arr_size))
                        } else {
                            (base_type, format!("*{}", var_name))
                        }
                    }
                    _ => {
                        // Regular pointer - need to handle nested pointers
                        // Build the full type string which includes all pointer levels
                        let full_type = self.type_to_c(ty);
                        
                        // Count trailing stars (pointer levels)
                        let stars_count = full_type.chars().rev().take_while(|c| *c == '*').count();
                        
                        // Extract base type without stars
                        let base_no_stars = &full_type[0..full_type.len() - stars_count];
                        
                        // Build declarator with appropriate stars
                        let mut declarator = String::new();
                        for _ in 0..stars_count {
                            declarator.push('*');
                        }
                        declarator.push_str(var_name);
                        
                        (base_no_stars.to_string(), declarator)
                    }
                }
            }
            _ => (self.type_to_c(ty), var_name.to_string()),
        }
    }


    fn binary_op_to_c(&self, op: &BinaryOp) -> String {
        match op {
            BinaryOp::Add => "+",
            BinaryOp::Subtract => "-",
            BinaryOp::Multiply => "*",
            BinaryOp::Divide => "/",
            BinaryOp::Modulo => "%",
            BinaryOp::Equal => "==",
            BinaryOp::NotEqual => "!=",
            BinaryOp::Less => "<",
            BinaryOp::Greater => ">",
            BinaryOp::LessEqual => "<=",
            BinaryOp::GreaterEqual => ">=",
            BinaryOp::LogicalAnd => "&&",
            BinaryOp::LogicalOr => "||",
            BinaryOp::BitwiseAnd => "&",
            BinaryOp::BitwiseOr => "|",
            BinaryOp::BitwiseXor => "^",
            BinaryOp::LeftShift => "<<",
            BinaryOp::RightShift => ">>",
        }.to_string()
    }

    fn unary_op_to_c(&self, op: &UnaryOp) -> String {
        match op {
            UnaryOp::Not => "!",
            UnaryOp::BitwiseNot => "~",
            UnaryOp::Minus => "-",
            UnaryOp::Plus => "+",
            UnaryOp::Dereference => "*",
            UnaryOp::Reference => "&",
        }.to_string()
    }
}

pub fn generate(program: &Program) -> Result<String, CompileError> {
    let mut generator = CodeGenerator::new();
    generator.generate_program(program)?;
    Ok(generator.output)
}
