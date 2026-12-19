use crate::{BuilderWrapper, variable::AstTypes};
use cranelift_codegen::ir::{InstBuilder, Value};
use pnos_ast::CalcToValue;
pub fn assign_match(data: &pnos_ast::AllowAsign, builder: &mut BuilderWrapper) -> Value {
    match data.try_ast_type() {
        pnos_ast::AllowAsign::Variable(v) => {
            let var = builder.var.get(v.as_str()).unwrap();
            builder.builder.use_var(var.1)
        }
        pnos_ast::AllowAsign::CalcAst(v) => {
            crate::calc::match_calc(v.clone(), &mut builder.builder)
        }
        pnos_ast::AllowAsign::Value(v) => v.extract_value(&mut builder.builder),
        pnos_ast::AllowAsign::FunctionCall(name, params) => {
            let fn_ref = builder.fn_list.list.get(&name).unwrap().clone();
            let params_values = params
                .iter()
                .map(|data| assign_match(data, builder))
                .collect::<Vec<_>>();
            let inst = builder.builder.ins().call(fn_ref, &params_values);
            builder.builder.inst_results(inst)[0]
        }
        _ => todo!(), //because we don't need return; to break
    }
}
