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
use cranelift_codegen::Context;
use cranelift_module::{FuncId, Module};
use function::{BuilderWrapper, MakeNewFunction};
use helper::AotCompiler;
pub struct FunctionList {
    list: HashMap<String, FuncId>,
}
pub struct FunctionRefs {
    list: HashMap<String, cranelift_codegen::ir::FuncRef>,
    // parametrs: Option<(HashMap<String, usize>, Vec<pnos_ast::TypesKind>)>,
}
fn exec(ast: pnos_ast::Void) -> (AotCompiler, String) {
    let mut compiler = AotCompiler::new().unwrap();
    let module = &mut compiler.module;
    let mut fn_list = FunctionList {
        list: HashMap::new(),
    };
    let mut ir = String::new();
    match ast {
        pnos_ast::Void::Function(v) => {
            let functions = v
                .iter()
                .map(|function| {
                    let func = MakeNewFunction::new(module, &function);
                    let pnos_ast::Function::Declare {
                        name,
                        parametrs: _,
                        return_type: _,
                        block,
                        is_public: _,
                    } = function;
                    fn_list.list.insert(name.clone(), func.func_id);
                    (block, func)
                })
                .collect::<Vec<_>>();
            for mut fill_func in functions {
                let fn_params = fill_func.1.parametrs.clone();
                fill_func.1.fill(module, fill_func.0, &fn_list, fn_params);
                let mut ctx = Context::for_function(fill_func.1.func.clone());
                ir.push_str(format!("{:#?}", fill_func.1.func).as_str());
                module
                    .define_function(fill_func.1.func_id, &mut ctx)
                    .unwrap();
                module.clear_context(&mut ctx);
            }
        }
    }
    (compiler, ir)
}
pub fn codegen(ast: pnos_ast::Void, ir_emit: bool) {
    let compiler = exec(ast);
    if ir_emit {
        println!("----------ir----------\n{}", compiler.1);
    }
    compiler.0.write("main.o").unwrap();
    println!("✓ main.o created");
}
