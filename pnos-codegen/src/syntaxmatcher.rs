use crate::{BuilderWrapper, assign::assign_match, variable};
use cranelift_codegen::ir::InstBuilder;
use variable::AstTypes;
pub fn match_next(builder: &mut BuilderWrapper, block: &pnos_ast::Block) {
    let mut is_returned = false;
    let pnos_ast::Block::Declare(syntaxs) = block;
    for rule in syntaxs {
        println!("rule {:?}", rule);
        if is_returned {
            builder.builder.ins().return_(&[]);
        }
        match rule {
            //define return keyword to run
            pnos_ast::SyntaxDefiner::ReturnKeyword(pnos_ast::AllowAsign::CalcAst(
                pnos_ast::CalculateAst::Type(v),
            )) => {
                is_returned = true;
                let re = v.extract_value(&mut builder.builder);
                builder.builder.ins().return_(&[re]);
            }
            pnos_ast::SyntaxDefiner::ReturnKeyword(pnos_ast::AllowAsign::None) => {
                is_returned = !is_returned;
                builder.builder.ins().return_(&[]);
            }
            //define variable
            pnos_ast::SyntaxDefiner::Variable(v) => variable::variable_matcher(v, builder),
            pnos_ast::SyntaxDefiner::ReturnKeyword(data) => {
                is_returned = true;
                let re = assign_match(data, builder);
                builder.builder.ins().return_(&[re]);
            }
        }
    }

    if !is_returned {
        builder.builder.ins().return_(&[]);
    }
}
