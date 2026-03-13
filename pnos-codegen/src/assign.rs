use crate::{BuilderWrapper, variable::AstTypes};
use cranelift_codegen::ir::{InstBuilder, Value};

// pub trait EntryToAssign {
//     fn extract_assign(&self) -> pnos_ast::AllowAsign;
// }
// impl EntryToAssign for pnos_ast::AAEntry {
//     fn extract_assign(&self) -> pnos_ast::AllowAsign {
//         let pnos_ast::AAEntry::Entry(v) = self.clone();
//         v
//     }
// }

pub fn assign_match(data: &pnos_ast::AllowAsign, builder: &mut BuilderWrapper) -> Value {
    match data {
        pnos_ast::AllowAsign::Variable(v) => {
            let var = builder.var.var.get(v.as_str()).unwrap();
            builder.builder.use_var(var.1)
        }
        pnos_ast::AllowAsign::CalcAst { .. } => crate::calc::match_calc(data.clone(), builder),
        pnos_ast::AllowAsign::Value(v) => v.extract_value(&mut builder.builder),
        pnos_ast::AllowAsign::FunctionCall(name, params) => {
            let fn_ref = builder.fn_list.list.get(name).unwrap().clone();
            let params_values = params
                .iter()
                .map(|data| assign_match(data, builder))
                .collect::<Vec<_>>();
            let inst = builder.builder.ins().call(fn_ref, &params_values);
            builder.builder.inst_results(inst)[0]
        }
        pnos_ast::AllowAsign::Neg(data) => {
            let value = assign_match(data, builder);
            builder.builder.ins().ineg(value)
        }
        _ => todo!(), //because we don't need return; to break
    }
}
