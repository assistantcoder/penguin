use std::{env, fs, path::PathBuf};
pub fn read_path(path: String) -> Result<(String, PathBuf), std::io::Error> {
    let mut path_buf = env::current_exe()?;
    path_buf.push(&path);
    let output = fs::read_to_string(&path)?;
    Ok((output, path_buf))
}

pub fn build(path: String, ir_emit: bool) {
    match read_path(path) {
        Ok(v) => pnos_codegen::codegen(pnos_parser::parse(v.0), ir_emit),
        Err(err) => println!("{err}"),
    }
}
pub fn check(path: String) {
    match read_path(path) {
        Ok(v) => pnos_check::check_entry(pnos_parser::parse(v.0)),
        Err(err) => println!("{err}"),
    }
}
