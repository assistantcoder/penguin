use std::collections::HashMap;

use pnos_ast;
mod assign;
mod block;
mod calc;
mod function;
mod helper;
mod syntaxmatcher;
mod variable;
use block::make_block;
use cranelift_codegen::{Context, FinalizedRelocTarget::Func, ir::FuncRef};
use cranelift_module::Module;
use function::{BuilderWrapper, MakeNewFunction};
use helper::AotCompiler;
pub struct FunctionList {
    list: HashMap<String, FuncRef>,
}
fn exec(ast: pnos_ast::Void) -> AotCompiler {
    let mut compiler = AotCompiler::new().unwrap();
    let module = &mut compiler.module;
    let mut fn_list = FunctionList {
        list: HashMap::new(),
    };
    match ast {
        pnos_ast::Void::Function(v) => {
            let functions = v
                .iter()
                .map(|function| {
                    let mut func = MakeNewFunction::new(module, &function);
                    let pnos_ast::Function::Declare {
                        name,
                        parametrs: _,
                        return_type: _,
                        block,
                        is_public: _,
                    } = function;
                    let fn_ref = module.declare_func_in_func(func.func_id, &mut func.func);
                    fn_list.list.insert(name.clone(), fn_ref);
                    (block, func)
                })
                .collect::<Vec<_>>();
            for mut fill_func in functions {
                fill_func.1.fill(fill_func.0, &fn_list);
                let mut ctx = Context::for_function(fill_func.1.func.clone());
                println!("----------ir--------------");
                println!("{:?}", fill_func.1.func);
                module
                    .define_function(fill_func.1.func_id, &mut ctx)
                    .unwrap();
                module.clear_context(&mut ctx);
            }
        }
    }
    /*
    let mut sig = Signature::new(CallConv::SystemV);
    sig.params.push(AbiParam::new(types::I32));   // أول parameter
    sig.params.push(AbiParam::new(types::I32));   // ثاني parameter
    sig.returns.push(AbiParam::new(types::I32));  // نوع الإرجاع
    let func_id = module.declare_function("main", Linkage::Export, &sig).unwrap();
    let mut func = Function::with_name_signature(UserFuncName::user(0, func_id.as_u32()), sig);
    let mut fb_ctx = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut func, &mut fb_ctx);
    let block0 = builder.create_block();                          // أنشئ block
    builder.append_block_params_for_function_params(block0);      // خله ياخذ params الدالة
    builder.switch_to_block(block0);                                // ابدأ تكتب هنا
    builder.seal_block(block0);
    let v0 = builder.block_params(block0)[0];
    let v1 = builder.block_params(block0)[1];

    let sum = builder.ins().iadd(v0, v1);
    builder.ins().return_(&[sum]);

    builder.finalize();
    let mut ctx = Context::for_function(func);
    module.define_function(func_id, &mut ctx).unwrap();
    module.clear_context(&mut ctx);
    */
    compiler
}
pub fn codegen(ast: pnos_ast::Void) {
    println!("{:?}", &ast);
    let compiler = exec(ast);
    compiler.write("main.o").unwrap();
    println!("✓ main.o created");
}
