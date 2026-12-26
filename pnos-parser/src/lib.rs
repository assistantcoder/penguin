use lalrpop_util::{ErrorRecovery, lalrpop_mod};
use pnos_ast::Void;
use pnos_error::get_position;
lalrpop_mod!(pub grammar, "/grammars/grammar.rs");
type PengunErr<'a> = &'a lalrpop_util::ErrorRecovery<usize, grammar::Token<'a>, &'static str>;
pub fn parse(input: String) -> Void {
    let mut errors: Vec<ErrorRecovery<usize, grammar::Token, &'static str>> = Vec::new();
    let parse_engine = grammar::VoidParser::new();
    let output = parse_engine.parse(&mut errors, &input).unwrap();
    dbg!(":#?", &output);
    dbg!("{:#?}", &errors);
    errors
        .iter()
        .for_each(|err| analyse_parse_error(err, &input));
    output
}
fn analyse_parse_error(errors: PengunErr, input: &str) {
    let lalrpop_util::ParseError::UnrecognizedToken { token, .. } = &errors.error else {
        todo!()
    };
    let offset = token.0..token.2;
    dbg!("{:#?}", &offset);
    let position = pnos_error::get_position(input, offset.start);
    let range = get_position(input, offset.start + 1).1..get_position(input, offset.end + 1).1;
    let error_data = pnos_error::ErrorData {
        line: position.0,
        range,
        err_type: pnos_error::PnosErrorType::Parse,
    };
    error_data.throw_err(input);
}
