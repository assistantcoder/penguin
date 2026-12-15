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
    ReturnKeyword(AllowAsign),
}
//This section for calculate and operations
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Oprators {
    Add,
    Sub,
    Div,
    Mul,
}
// #[derive(Debug, PartialEq, Clone)]
// pub enum CalculateAst {
//     Type(Types),
//     ExprBinary {
//         op: Oprators,
//         left: Box<CalculateAst>,
//         right: Box<CalculateAst>,
//     },
// }
//This section for variable, types and assignment
#[derive(Debug, PartialEq, Clone)]
pub enum AllowAsign {
    Entry(Box<AllowAsign>),
    Variable(String),
    CalcAst {
        op: Oprators,
        left: Box<AllowAsign>,
        right: Box<AllowAsign>,
    },
    FunctionCall(String, Vec<AllowAsign>),
    Value(Types),
    Neg(Box<AllowAsign>),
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
    Declare(String, AllowAsign),
    FromOld(String, AllowAsign),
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
// pub trait CalcToValue {
//     fn try_ast_type(&self) -> AllowAsign;
// }
// impl CalcToValue for AllowAsign {
//     fn try_ast_type(&self) -> AllowAsign {
//         if let AllowAsign::CalcAst(CalculateAst::Type(v)) = self {
//             AllowAsign::Value(v.clone())
//         } else {
//             self.clone()
//         }
//     }
// }
//========functions sction==============
#[derive(Debug)]
pub enum Function {
    Declare {
        name: String,
        parametrs: Option<HashMap<String, TypesKind>>,
        return_type: Option<TypesKind>,
        block: Block,
        is_public: bool,
    },
}
