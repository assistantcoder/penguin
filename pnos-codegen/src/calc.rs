use crate::{assign::assign_match, function::BuilderWrapper, variable::AstTypes};
use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::FunctionBuilder;
pub fn match_calc(data: pnos_ast::AllowAsign, builder: &mut BuilderWrapper) -> Value {
    // let pnos_ast::CalculateAst::ExprBinary { op, left, right } = data;
    println!("---------calcAst-------\n{:?}", data);
    // let mut two_values_found = (false, false);
    let mut two_values_value: (Option<Value>, Option<Value>) = (None, None);
    // let mut third_value: Option<Value> = None;
    match data {
        pnos_ast::AllowAsign::CalcAst { left, right, op } => {
            match *left {
                pnos_ast::AllowAsign::CalcAst { .. } => {
                    two_values_value.0 = Some(match_calc(*left, builder));
                }
                _ => two_values_value.0 = Some(assign_match(&*left, builder)),
                //assign::assign_match(&left, builder),
            }
            match *right {
                pnos_ast::AllowAsign::CalcAst { .. } => {
                    two_values_value.1 = Some(match_calc(*right, builder));
                }
                _ => two_values_value.1 = Some(assign_match(&*right, builder)),
            }

            // if two_values_found.0 && two_values_found.1 {
            cranlift_calc(two_values_value, &mut builder.builder, op)
            // } else {
            //     todo!()
            // }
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
    println!("{:?}", result);
    result
}
