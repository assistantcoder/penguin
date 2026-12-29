use crate::{assign::assign_match, function::BuilderWrapper};
use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::FunctionBuilder;
pub fn match_calc(
    data: pnos_ast::AllowAssign,
    builder: &mut BuilderWrapper,
) -> (Value, pnos_ast::TypesKind) {
    let mut two_values_value: (Option<Value>, Option<Value>) = (None, None);
    let pnos_ast::AllowAssign::CalcAst { op, left, right } = data else {
        panic!("Your compiler has error in parse rules");
    };
    let one = assign_match(&*left, builder);
    let two = assign_match(&*right, builder);
    two_values_value.0 = Some(one.0);
    two_values_value.1 = Some(two.0);
    let final_type = if one.1 == pnos_ast::TypesKind::Float && two.1 == pnos_ast::TypesKind::Float {
        pnos_ast::TypesKind::Float
    } else {
        pnos_ast::TypesKind::Float
    };
    (
        cranlift_calc(two_values_value, &mut builder.builder, op, final_type),
        final_type,
    )
}
fn cranlift_calc(
    value: (Option<Value>, Option<Value>),
    builder: &mut FunctionBuilder,
    op: pnos_ast::Oprators,
    num_type: pnos_ast::TypesKind,
) -> Value {
    let values = (value.0.unwrap(), value.1.unwrap());
    let result;
    if num_type == pnos_ast::TypesKind::Int {
        result = match op {
            pnos_ast::Oprators::Add => builder.ins().iadd(values.0, values.1),
            pnos_ast::Oprators::Sub => builder.ins().isub(values.0, values.1),
            pnos_ast::Oprators::Div => builder.ins().sdiv(values.0, values.1),
            pnos_ast::Oprators::Mul => builder.ins().imul(values.0, values.1),
        };
    } else {
        result = match op {
            pnos_ast::Oprators::Add => builder.ins().fadd(values.0, values.1),
            pnos_ast::Oprators::Sub => builder.ins().fsub(values.0, values.1),
            pnos_ast::Oprators::Div => builder.ins().fdiv(values.0, values.1),
            pnos_ast::Oprators::Mul => builder.ins().fmul(values.0, values.1),
        };
    }
    result
}
