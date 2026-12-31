use std::collections::HashMap;

#[derive(Debug)]
pub enum Block {
    Declare(Vec<SyntaxDefiner>),
}
#[derive(Debug)]
pub enum Void {
    Function(Vec<Function>),
}
#[derive(Debug)]
pub enum SyntaxDefiner {
    Variable(Variable),
    ReturnKeyword(AllowAssign),
    UnAssignCall(String, Vec<AllowAssign>),
    Err,
}
//This section for calculate and operations
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Oprators {
    Add,
    Sub,
    Div,
    Mul,
}
//This section for variable, types and assignment
#[derive(Debug, PartialEq, Clone)]
pub enum AllowAssign {
    Variable(String),
    CalcAst {
        op: Oprators,
        left: Box<AllowAssign>,
        right: Box<AllowAssign>,
    },
    FunctionCall(String, Vec<AllowAssign>),
    Value(Types),
    Neg(Box<AllowAssign>),
    None,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Types {
    Int(i64),
    Float(f64),
    Bool(bool),
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TypesKind {
    Int,
    Float,
    Bool,
}
#[derive(Debug, PartialEq)]
pub enum Variable {
    Declare(String, TypesKind, AllowAssign),
}
impl Types {
    pub fn kind(&self) -> TypesKind {
        match self {
            Types::Int(_) => TypesKind::Int,
            Types::Float(_) => TypesKind::Float,
            Types::Bool(_) => TypesKind::Bool,
        }
    }
}
//========functions sction==============
#[derive(Debug)]
pub enum Function {
    Declare {
        name: String,
        parametrs: Option<(HashMap<String, usize>, Vec<TypesKind>)>,
        return_type: Option<TypesKind>,
        block: Block,
        is_public: bool,
    },
}
