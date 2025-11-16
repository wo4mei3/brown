use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Bool,
    Char,
    String,
    Void,
    Pointer(Box<Type>),
    Array(Box<Type>, usize),
    Struct(String),
    Enum(String),
    Function(Vec<Type>, Box<Type>),
    Custom(String),
}

impl Type {
    pub fn to_string(&self) -> String {
        match self {
            Type::Int => "i32".to_string(),
            Type::Float => "f64".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Char => "char".to_string(),
            Type::String => "str".to_string(),
            Type::Void => "void".to_string(),
            Type::Pointer(inner) => format!("*{}", inner.to_string()),
            Type::Array(inner, size) => format!("{}[{}]", inner.to_string(), size),
            Type::Struct(name) => format!("struct {}", name),
            Type::Enum(name) => format!("enum {}", name),
            Type::Function(params, ret) => {
                let param_str = params.iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("fn({}) -> {}", param_str, ret.to_string())
            }
            Type::Custom(name) => name.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub param_type: Type,
    pub is_mutable: bool,
    pub is_reference: bool,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Expression(Expression),
    VarDecl {
        name: String,
        var_type: Option<Type>,
        value: Option<Expression>,
        is_mutable: bool,
        is_const: bool,
    },
    FuncDecl {
        name: String,
        params: Vec<Parameter>,
        return_type: Type,
        body: Vec<Statement>,
        is_unsafe: bool,
    },
    StructDecl {
        name: String,
        fields: Vec<(String, Type)>,
    },
    EnumDecl {
        name: String,
        variants: Vec<String>,
    },
    If {
        condition: Expression,
        then_body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    For {
        init: Option<Box<Statement>>,
        condition: Option<Expression>,
        update: Option<Expression>,
        body: Vec<Statement>,
    },
    Return(Option<Expression>),
    Break,
    Continue,
    Block(Vec<Statement>),
}

#[derive(Debug, Clone)]
pub enum Expression {
    Literal(Literal),
    Identifier(String),
    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
    },
    Call {
        func: Box<Expression>,
        args: Vec<Expression>,
    },
    FieldAccess {
        object: Box<Expression>,
        field: String,
    },
    Index {
        object: Box<Expression>,
        index: Box<Expression>,
    },
    Cast {
        expr: Box<Expression>,
        target_type: Type,
    },
    Assignment {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    IfExpr {
        condition: Box<Expression>,
        then_expr: Box<Expression>,
        else_expr: Option<Box<Expression>>,
    },
    Array(Vec<Expression>),
    StructLit {
        struct_name: String,
        fields: HashMap<String, Expression>,
    },
    Allocate(Box<Type>),
    Deallocate(Box<Expression>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    String(String),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    LogicalAnd,
    LogicalOr,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    LeftShift,
    RightShift,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Not,
    BitwiseNot,
    Minus,
    Plus,
    Dereference,
    Reference,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<Statement>,
}
