use crate::{BuilderWrapper, variable::AstTypes};
use cranelift_codegen::ir::Value;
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

        _ => todo!(), //because we don't need return; to break
    }
}
