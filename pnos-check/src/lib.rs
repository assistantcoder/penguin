use std::collections::HashMap;

use pnos_ast::AllowAssign;

#[derive(Debug)]
pub struct FnProfile {
    pub parametrs: Option<Vec<pnos_ast::TypesKind>>,
    pub return_type: Option<pnos_ast::TypesKind>,
}
pub fn check_entry(void: pnos_ast::Void) {
    let mut fn_list: HashMap<String, FnProfile> = HashMap::new();
    match void {
        pnos_ast::Void::Function(v) => {
            v.iter().for_each(|function| {
                let mut var_list: HashMap<String, pnos_ast::TypesKind> = HashMap::new();
                extract_functions(function, &mut fn_list, &mut var_list);
                let pnos_ast::Function::Declare { block, name, .. } = function;
                syntax_matcher(block, &fn_list, &mut var_list, name);
                dbg!("{:#?}", var_list);
            });
        }
    }
    dbg!("{:?}", fn_list);
}
fn extract_functions(
    functions: &pnos_ast::Function,
    fn_list: &mut HashMap<String, FnProfile>,
    var_list: &mut HashMap<String, pnos_ast::TypesKind>,
) {
    let pnos_ast::Function::Declare {
        name,
        parametrs,
        return_type,
        block: _,
        is_public: _,
    } = functions;
    fn_list.insert(
        name.to_string(),
        FnProfile {
            parametrs: if let Some(type_params) = parametrs {
                Some(type_params.1.clone())
            } else {
                None
            },
            return_type: *return_type,
        },
    );
    if let Some(params) = parametrs {
        params.0.iter().for_each(|item| {
            var_list.insert(item.0.to_string(), params.1[item.1.clone()]);
        });
    }
}

//section of matchers

fn syntax_matcher(
    block: &pnos_ast::Block,
    fn_list: &HashMap<String, FnProfile>,
    var_list: &mut HashMap<String, pnos_ast::TypesKind>,
    name: &String,
) {
    let pnos_ast::Block::Declare(syntax) = block;
    syntax.iter().for_each(|s| match s {
        pnos_ast::SyntaxDefiner::Variable(pnos_ast::Variable::Declare(
            name,
            var_type,
            assigned,
        )) => {
            if let Some(expected_tyoe) = assign_type_extractor(assigned, fn_list, var_list, None)
                && expected_tyoe == *var_type
            {
                var_list.insert(name.to_string(), *var_type);
            } else {
                dbg!("unmatched types");
            }
        }
        pnos_ast::SyntaxDefiner::ReturnKeyword(assigned) => {
            let fn_profile = fn_list.get(name);
            let FnProfile {
                parametrs: _,
                return_type,
            } = fn_profile.unwrap();
            if let Some(return_type) = return_type {
                if let Some(expected_tyoe) =
                    assign_type_extractor(&assigned, fn_list, var_list, None)
                    && expected_tyoe == *return_type
                {
                    if expected_tyoe == *return_type {
                        var_list.insert(name.to_string(), expected_tyoe);
                    } else {
                        dbg!("unmatched types");
                    }
                } else {
                    dbg!("gg");
                }
            } else {
                dbg!("can't return a value in void function");
            }
        }

        _ => {}
    });
}

fn assign_type_extractor(
    assigned: &pnos_ast::AllowAssign,
    fn_list: &HashMap<String, FnProfile>,
    var_list: &mut HashMap<String, pnos_ast::TypesKind>,
    final_type: Option<pnos_ast::TypesKind>,
) -> Option<pnos_ast::TypesKind> {
    match &assigned {
        AllowAssign::Value(v) => Some(v.kind()),
        &AllowAssign::Variable(v) => {
            let var = var_list.get(v);
            if var.is_some() {
                Some(*var.unwrap())
            } else {
                dbg!("unexist variable");
                None
            }
        }
        AllowAssign::CalcAst { left, right, .. } => {
            if let Some(left) = assign_type_extractor(&*left, fn_list, var_list, final_type)
                && let Some(right) = assign_type_extractor(&*right, fn_list, var_list, final_type)
            {
                if left == right
                    && (left == pnos_ast::TypesKind::Int || left == pnos_ast::TypesKind::Float)
                {
                    Some(left)
                } else {
                    dbg!("the calculation exprision has incompatible or un calculatable types");
                    None
                }
            } else {
                None
            }
        }
        AllowAssign::FunctionCall(name, _) => {
            let func = fn_list.get(name);
            if let Some(maybe_value_type) = func {
                if let Some(value_type) = maybe_value_type.return_type {
                    Some(value_type)
                } else {
                    None
                }
            } else {
                None
            }
        }
        AllowAssign::Neg(v) => assign_type_extractor(v, fn_list, var_list, final_type),
        AllowAssign::None => None,
    }
}
