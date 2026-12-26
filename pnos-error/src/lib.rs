use std::{iter, ops::Range};

use colored_text::Colorize;
#[derive(Debug)]
pub enum PnosErrorType {
    Parse,
}
#[derive(Debug)]
pub struct ErrorData {
    pub line: usize,
    pub range: Range<usize>,
    pub err_type: PnosErrorType,
}
impl ErrorData {
    pub fn throw_err(&self, input: &str) {
        println!(
            "Err type: {:?} in {}[{}:{}]",
            self.err_type, self.line, self.range.start, self.range.end
        );
        let lines = input.rsplit("\n").collect::<Vec<_>>();
        let err_domain = lines[lines.len() - self.line].to_string();
        let mut pointer_push = String::new();
        let tmp = iter::repeat("^")
            .take(self.range.clone().count())
            .collect::<String>();
        let pointer = tmp.as_str();
        pointer_push.push_str(pointer);
        let spaces = iter::repeat(" ").take(self.range.start).collect::<String>();
        println!("==>: {}\n     {}{}", err_domain, spaces, pointer_push.red());
    }
}
pub fn get_position(input: &str, offset: usize) -> (usize, usize) {
    let before = &input[..offset];
    let line = before.matches("\n").count() + 1;
    let token = before.rsplit("\n").next().unwrap().chars().count() + 1;
    (line, token)
}
