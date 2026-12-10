use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::FunctionBuilder;

use crate::variable::AstTypes;
/*enum CranliftCalcAst {
    CranliftValue(Value),
    ExprBinary {
        op: pnos_ast::Oprators,
        left: Box<CranliftCalcAst>,
        right: Box<CranliftCalcAst>,
    },
}
trait SwitchToCranliftCalcast {
    fn switch(data: pnos_ast::CalculateAst);
}
impl SwitchToCranliftCalcast for pnos_ast::CalculateAst {
    fn switch(data: pnos_ast::CalculateAst) {
        let pnos_ast::CalculateAst::ExprBinary { op, left, right } = data else {
            todo!()
        };
    }
}*/
pub fn match_calc(data: pnos_ast::CalculateAst, builder: &mut FunctionBuilder) -> Value {
    // let pnos_ast::CalculateAst::ExprBinary { op, left, right } = data;
    println!("---------calcAst-------\n{:?}", data);
    // let mut two_values_found = (false, false);
    let mut two_values_value: (Option<Value>, Option<Value>) = (None, None);
    // let mut third_value: Option<Value> = None;
    match data {
        pnos_ast::CalculateAst::ExprBinary { left, right, op } => {
            match *left {
                pnos_ast::CalculateAst::ExprBinary { .. } => {
                    two_values_value.0 = Some(match_calc(*left, builder));
                }
                pnos_ast::CalculateAst::Type(v) => {
                    // two_values_found.0 = true;
                    two_values_value.0 = Some(v.extract_value(builder));
                }
            }
            match *right {
                pnos_ast::CalculateAst::ExprBinary { .. } => {
                    two_values_value.1 = Some(match_calc(*right, builder));
                }
                pnos_ast::CalculateAst::Type(v) => {
                    // two_values_found.1 = true;
                    two_values_value.1 = Some(v.extract_value(builder));
                }
            }

            // if two_values_found.0 && two_values_found.1 {
            cranlift_calc(two_values_value, builder, op)
            // } else {
            //     todo!()
            // }
        }
        pnos_ast::CalculateAst::Type(v) => v.extract_value(builder),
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
