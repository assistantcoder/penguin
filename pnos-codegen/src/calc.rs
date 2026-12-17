use crate::{assign::assign_match, function::BuilderWrapper};
use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::FunctionBuilder;
pub fn match_calc(data: pnos_ast::AllowAssign, builder: &mut BuilderWrapper) -> Value {
    let mut two_values_value: (Option<Value>, Option<Value>) = (None, None);
    match data {
        pnos_ast::AllowAssign::CalcAst { left, right, op } => {
            match *left {
                pnos_ast::AllowAssign::CalcAst { .. } => {
                    two_values_value.0 = Some(match_calc(*left, builder));
                }
                _ => two_values_value.0 = Some(assign_match(&*left, builder)),
            }
            match *right {
                pnos_ast::AllowAssign::CalcAst { .. } => {
                    two_values_value.1 = Some(match_calc(*right, builder));
                }
                _ => two_values_value.1 = Some(assign_match(&*right, builder)),
            }

            cranlift_calc(two_values_value, &mut builder.builder, op)
        }
        _ => todo!(),
    }
}
fn cranlift_calc(
    value: (Option<Value>, Option<Value>),
    builder: &mut FunctionBuilder,
    op: pnos_ast::Oprators,
) -> Value {
    let values = (value.0.unwrap(), value.1.unwrap());
    let result = match op {
        pnos_ast::Oprators::Add => builder.ins().iadd(values.0, values.1),
        pnos_ast::Oprators::Sub => builder.ins().isub(values.0, values.1),
        pnos_ast::Oprators::Div => builder.ins().sdiv(values.0, values.1),
        pnos_ast::Oprators::Mul => builder.ins().imul(values.0, values.1),
    };
    result
}
