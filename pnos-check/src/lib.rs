use std::collections::HashMap;

use pnos_ast::{AllowAssign, TypesKind};

#[derive(Debug)]
struct FnProfile {
    parametrs: Option<Vec<pnos_ast::TypesKind>>,
    return_type: Option<pnos_ast::TypesKind>,
}
pub fn check_entry(void: pnos_ast::Void) {
    let mut fn_list: HashMap<String, FnProfile> = HashMap::new();
    let mut var_list: HashMap<String, HashMap<String, pnos_ast::TypesKind>> = HashMap::new();
    match void {
        pnos_ast::Void::Function(v) => {
            v.iter().for_each(|function| {
                extract_functions(function, &mut fn_list, &mut var_list);
            });
            v.iter().for_each(|function| {
                let pnos_ast::Function::Declare { block, name, .. } = function;
                syntax_matcher(
                    block,
                    &mut fn_list,
                    &mut var_list.get_mut(name).unwrap(),
                    name,
                );
                dbg!("{:#?}", &var_list);
            });
        }
    }
    dbg!("{:?}", fn_list);
}
fn extract_functions(
    functions: &pnos_ast::Function,
    fn_list: &mut HashMap<String, FnProfile>,
    var_list: &mut HashMap<String, HashMap<String, pnos_ast::TypesKind>>,
) {
    let pnos_ast::Function::Declare {
        name,
        parametrs,
        return_type,
        block: _,
        is_public: _,
    } = functions;
    let var_container = if let Some(params) = parametrs {
        params
            .0
            .iter()
            .map(|item| (item.0.to_string(), params.1[item.1.clone()]))
            .collect::<HashMap<String, pnos_ast::TypesKind>>()
    } else {
        HashMap::new()
    };
    var_list.insert(name.to_string(), var_container);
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
            if let Some(expected_tyoe) =
                assign_type_extractor(assigned, fn_list, None, var_list, name)
                && expected_tyoe == *var_type
            {
                var_list.insert(name.to_string(), *var_type);
            } else {
                dbg!("unmatched types");
            }
        }
        pnos_ast::SyntaxDefiner::ReturnKeyword(assigned) => {
            let fn_profile = fn_list.get(name).unwrap();
            if let Some(return_type) = fn_profile.return_type {
                if let Some(expected_tyoe) =
                    assign_type_extractor(&assigned, fn_list, None, var_list, name)
                    && expected_tyoe == return_type
                {
                    if expected_tyoe != return_type {
                        dbg!("unmatched types");
                    }
                } else {
                    dbg!("gg");
                }
            } else {
                dbg!("can't return a value in void function");
            }
        }
        pnos_ast::SyntaxDefiner::UnAssignCall(name, params) => {
            let func = fn_list.get(name);
            if let Some(profile) = func {
                function_params_compare(&profile.parametrs, params, fn_list, var_list, name);
                if profile.return_type.is_some() {
                    dbg!("you use a return function without an assignable rule");
                }
            } else {
                dbg!("unexist function");
            }
        }
        _ => {}
    });
}
fn assign_type_extractor(
    assigned: &pnos_ast::AllowAssign,
    fn_list: &HashMap<String, FnProfile>,
    final_type: Option<pnos_ast::TypesKind>,
    var_list: &mut HashMap<String, pnos_ast::TypesKind>,
    name: &String,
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
            if let Some(left) = assign_type_extractor(&*left, fn_list, final_type, var_list, name)
                && let Some(right) =
                    assign_type_extractor(&*right, fn_list, final_type, var_list, name)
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
        AllowAssign::FunctionCall(name, params) => {
            let func = fn_list.get(name);
            if let Some(maybe_value_type) = func {
                function_params_compare(
                    &maybe_value_type.parametrs,
                    params,
                    fn_list,
                    var_list,
                    name,
                );
                if let Some(value_type) = maybe_value_type.return_type {
                    Some(value_type)
                } else {
                    dbg!("you use a non-return function assignable rule");
                    None
                }
            } else {
                dbg!("unexist function");
                None
            }
        }
        AllowAssign::Neg(v) => assign_type_extractor(v, fn_list, final_type, var_list, name),
        AllowAssign::None => None,
    }
}
fn function_params_compare(
    expected: &Option<Vec<TypesKind>>,
    params: &Vec<AllowAssign>,
    fn_list: &HashMap<String, FnProfile>,
    var_list: &mut HashMap<String, pnos_ast::TypesKind>,
    name: &String,
) {
    if let Some(expected_params) = expected {
        expected_params.iter().enumerate().for_each(|item| {
            if let Some(extracted_type) =
                assign_type_extractor(&params[item.0], fn_list, None, var_list, name)
                && extracted_type != *item.1
            {
                dbg!(format!("unmatched parametr number {}", &item.0));
            } else {
                dbg!("something wrong");
            }
        });
    }
}
