use crate::function::BuilderWrapper;
use std::collections::HashMap;
pub fn make_block(
    builder: &mut BuilderWrapper,
    block: &pnos_ast::Block,
    func_prametrs: Option<(HashMap<String, usize>, Vec<pnos_ast::TypesKind>)>,
) {
    let block0 = builder.builder.create_block();
    builder.builder.switch_to_block(block0);
    builder.builder.seal_block(block0);
    builder
        .builder
        .append_block_params_for_function_params(block0);
    if let Some(param) = func_prametrs {
        param.0.iter().for_each(|val| {
            let cranelift_value = builder.builder.block_params(block0)[*val.1];
            builder.var.new_noassign(
                val.0,
                param.1[*val.1],
                cranelift_value,
                &mut builder.builder,
            );
        })
    }
    crate::syntaxmatcher::match_next(builder, block);
}
