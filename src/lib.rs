use crate::doctype::ParseError;
use parser::Parser;
use renderer::HtmlRenderer;
use scanner::Scanner;
use std::fs;

mod char_width;
pub mod doctype;
mod parser;
mod renderer;
mod scanner;

pub const FORMAT: &str = "        ";

/// 避免XXS漏洞
fn html_escape(text: &str) -> String {
    text.replace("\r\n","\n")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

pub fn run(config: Config) -> Result<(), ParseError> {
    let content = fs::read_to_string(config.file_path)?;
    let doc = html_escape(&content);
    let mut scanner = Scanner::new(&doc);
    scanner.tokenize()?;
    let parser = Parser::new(scanner.token);
    let mut renderer = HtmlRenderer::new();
    let html = renderer.render(scanner.meta, parser.parse());
    fs::write("output.html", html)?;
    Ok(())
}

pub struct Config {
    pub file_path: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();
        Ok(Config {
            file_path: match args.next() {
                Some(arg) => arg,
                None => return Err("Didn't get a file name"),
            },
        })
    }
}
