use crate::variable::{self, TypesKind};
use crate::{FunctionList, FunctionRefs};
use cranelift_codegen::ir::{AbiParam, Function, Signature, UserFuncName};
use cranelift_codegen::isa::CallConv;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use cranelift_object::ObjectModule;
use pnos_ast;
use std::collections::HashMap;
pub struct BuilderWrapper<'a> {
    pub builder: FunctionBuilder<'a>,
    pub var: variable::VariablesLeader,
    pub fn_list: &'a FunctionRefs,
}
pub struct MakeNewFunction {
    pub func_id: FuncId,
    pub func: Function,
    pub parametrs: Option<(HashMap<String, usize>, Vec<pnos_ast::TypesKind>)>,
}
impl MakeNewFunction {
    pub fn new(module: &mut ObjectModule, fn_ast: &pnos_ast::Function) -> MakeNewFunction {
        let pnos_ast::Function::Declare {
            name,
            parametrs,
            return_type,
            block: _,
            is_public,
        } = fn_ast;
        //for check pub and create profile
        let profile = if *is_public || name == "main" {
            (Linkage::Export, CallConv::SystemV)
        } else {
            (Linkage::Local, CallConv::Fast)
        };
        let mut sig = Signature::new(profile.1); //nearby
        if let Some(parametrs) = parametrs {
            parametrs.1.iter().for_each(|i| {
                sig.params.push(AbiParam::new(i.as_irtype()));
            });
        }
        if let Some(rt) = return_type {
            sig.returns.push(AbiParam::new(rt.as_irtype()));
        }
        let func_id = module
            .declare_function(name.as_str(), profile.0, &sig)
            .unwrap();
        let func = Function::with_name_signature(UserFuncName::user(0, func_id.as_u32()), sig);
        MakeNewFunction {
            func_id,
            func,
            parametrs: parametrs.clone(),
        }
    }
    pub fn fill(
        &mut self,
        module: &mut ObjectModule,
        block: &pnos_ast::Block,
        fn_list: &FunctionList,
        parametrs: Option<(HashMap<String, usize>, Vec<pnos_ast::TypesKind>)>,
    ) {
        let fn_refs = FunctionRefs {
            list: fn_list
                .list
                .iter()
                .map(|(name, func_id)| {
                    (
                        name.clone(),
                        module.declare_func_in_func(*func_id, &mut self.func),
                    )
                })
                .collect(),
            // parametrs,
        };
        let mut fb_ctx = FunctionBuilderContext::new();
        let kind_builder = FunctionBuilder::new(&mut self.func, &mut fb_ctx);
        let mut builder = BuilderWrapper {
            builder: kind_builder,
            var: variable::VariablesLeader::init(),
            fn_list: &fn_refs,
        };
        crate::make_block(&mut builder, block, parametrs);
        /////////
        builder.builder.finalize();
    }
}
