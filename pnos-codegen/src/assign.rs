use crate::{BuilderWrapper, variable::AstTypes};
use cranelift_codegen::ir::{InstBuilder, Value};

pub fn assign_match(
    data: &pnos_ast::AllowAssign,
    builder: &mut BuilderWrapper,
) -> (Value, pnos_ast::TypesKind) {
    match data {
        pnos_ast::AllowAssign::Variable(v) => {
            let var = builder.var.var.get(v.as_str()).unwrap();
            (builder.builder.use_var(var.1), var.0)
        }
        pnos_ast::AllowAssign::CalcAst { .. } => crate::calc::match_calc(data.clone(), builder),
        pnos_ast::AllowAssign::Value(v) => (v.extract_value(&mut builder.builder), v.kind()),
        pnos_ast::AllowAssign::FunctionCall(name, params) => {
            let fn_ref = builder.fn_list.list.get(name).unwrap().clone();
            let params_values = params
                .iter()
                .map(|data| assign_match(data, builder).0)
                .collect::<Vec<_>>();
            let inst = builder.builder.ins().call(fn_ref, &params_values);
            (
                builder.builder.inst_results(inst)[0],
                pnos_ast::TypesKind::Float,
            )
        }
        pnos_ast::AllowAssign::Neg(data) => {
            let value = assign_match(data, builder);
            (builder.builder.ins().ineg(value.0), value.1)
        }
        _ => todo!(), //because we don't need return; to break
    }
}
