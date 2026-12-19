use pnos_ast;
use std::collections::HashMap;
mod assign;
mod block;
mod calc;
mod function;
mod helper;
mod syntaxmatcher;
mod variable;
use block::make_block;
use cranelift_codegen::{Context, ir::FuncRef};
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
    compiler
}
pub fn codegen(ast: pnos_ast::Void) {
    println!("{:?}", &ast);
    let compiler = exec(ast);
    compiler.write("main.o").unwrap();
    println!("✓ main.o created");
}
