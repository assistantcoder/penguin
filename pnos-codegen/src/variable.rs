use crate::{assign::assign_match, function::BuilderWrapper};
use cranelift_codegen::{
    entity::EntityRef,
    ir::{InstBuilder, Value, types},
};
use cranelift_frontend::{FunctionBuilder, Variable};
use std::collections::HashMap;

pub trait AstTypes {
    fn extract_value(&self, builder: &mut FunctionBuilder) -> Value;
}
pub trait TypesKind {
    fn as_irtype(&self) -> types::Type;
}
impl AstTypes for pnos_ast::Types {
    fn extract_value(&self, builder: &mut FunctionBuilder) -> Value {
        match self {
            Self::Int(v) => builder.ins().iconst(self.kind().as_irtype(), *v),
            Self::Float(v) => builder.ins().f64const(*v),
            Self::Bool(v) => builder.ins().iconst(self.kind().as_irtype(), *v as i64),
        }
    }
}
impl TypesKind for pnos_ast::TypesKind {
    fn as_irtype(&self) -> types::Type {
        match self {
            Self::Int => types::I64,
            Self::Float => types::F64,
            Self::Bool => types::I8,
        }
    }
}
#[derive(Debug)]
pub struct VariablesLeader {
    pub var: HashMap<String, (pnos_ast::TypesKind, Variable)>,
    index: usize,
}
impl VariablesLeader {
    pub fn init() -> VariablesLeader {
        VariablesLeader {
            var: HashMap::new(),
            index: 0,
        }
    }
    pub fn _new(
        &mut self,
        name: &String,
        typekind: pnos_ast::TypesKind,
        node: &pnos_ast::AllowAssign,
        builder: &mut BuilderWrapper,
    ) {
        let value_for_variable = assign_match(node, builder);
        let new_var = Variable::new(builder.var.index);
        builder.builder.declare_var(new_var, typekind.as_irtype());
        builder.builder.def_var(new_var, value_for_variable.0);
        self.var.insert(name.to_string(), (typekind, new_var));
        self.index += 1;
    }
    pub fn new_noassign(
        &mut self,
        name: &String,
        typekind: pnos_ast::TypesKind,
        value: Value,
        builder: &mut FunctionBuilder,
    ) {
        let value_for_variable = value;
        let new_var = Variable::new(self.index);
        builder.declare_var(new_var, typekind.as_irtype());
        builder.def_var(new_var, value_for_variable);
        self.var.insert(name.to_string(), (typekind, new_var));
        self.index += 1;
    }
}
pub fn variable_matcher(data: &pnos_ast::Variable, builder: &mut BuilderWrapper) {
    match data {
        pnos_ast::Variable::Declare(name, typekind, node) => {
            let value_for_variable = assign_match(node, builder);
            let new_var = Variable::new(builder.var.index);
            builder.builder.declare_var(new_var, typekind.as_irtype());
            builder.builder.def_var(new_var, value_for_variable.0);
            builder
                .var
                .var
                .insert(name.to_string(), (*typekind, new_var));
            builder.var.index += 1;
        }
    }
}
