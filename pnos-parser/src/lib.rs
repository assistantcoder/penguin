use lalrpop_util::{ErrorRecovery, lalrpop_mod};
use pnos_ast::Void;
use pnos_error::get_position;
lalrpop_mod!(pub grammar, "/grammars/grammar.rs");
type PengunErr<'a> = &'a lalrpop_util::ErrorRecovery<usize, grammar::Token<'a>, &'static str>;
pub fn parse(input: String) -> Void {
    let mut errors: Vec<ErrorRecovery<usize, grammar::Token, &'static str>> = Vec::new();
    let parse_engine = grammar::VoidParser::new();
    let output = parse_engine.parse(&mut errors, &input).unwrap();
    dbg!("{:#?}", &errors);
    if !errors.is_empty() {
        analyse_parse_error(&errors[0], &input);
    }
    output
}
fn analyse_parse_error(errors: PengunErr, input: &str) {
    let offset = errors.dropped_tokens[0].0;
    let position = pnos_error::get_position(input, offset);
    let range = get_position(input, offset).1
        ..get_position(
            input,
            errors.dropped_tokens[errors.dropped_tokens.len() - 1].0,
        )
        .1;
    let error_data = pnos_error::ErrorData {
        line: position.0,
        range,
        err_type: pnos_error::PnosErrorType::Parse,
    };
    error_data.throw_err(input);
}
