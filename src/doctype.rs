use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug)]
#[derive(PartialEq)]
// 唯一使用&str不复杂的地方,省了一点点.to_string.其他enum使用&str会被借用检查器虐爆,你猜我是怎么知道的😭
pub enum TokenType<'a> {
    // 文本
    Newline,
    Paragraph(Vec<Inline>),

    // 标题
    Heading(usize, Vec<Inline>),

    // 列表
    List(&'a str),

    // 代码块
    CodeFence(&'a str, &'a str), // 语言标识, 代码内容

    // 引用
    BlockQuote(&'a str, &'a str),

    // 分隔线
    HorizontalRule,

    // 表格
    Table(&'a str),

    // 对齐
    Align(usize),
}

#[derive(Debug, Clone)]
#[derive(PartialEq)]
pub enum Inline {
    Text(String),
    Bold,
    Italic,
    Underline,
    Delete,
    Link(String),
    Image(String),
    Color(String),
    Background(String),
    Code,
    End,
}

pub enum Document {
    Heading { level: usize, content: String },
    Paragraph { content: String },
    List { content: String },
    CodeBlock { language: String, content: String },
    Quote { extension: String, content: String },
    Table { content: String },
    HorizontalRule,
    Newline,
    Alignment { alignment: usize },
}

#[derive(Debug)]
pub enum Alignment {
    Left,
    Center,
    Right,
    Justify,
}

impl Display for Alignment {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            Alignment::Left => write!(f, "left"),
            Alignment::Center => write!(f, "center"),
            Alignment::Right => write!(f, "right"),
            Alignment::Justify => write!(f, "justify"),
        }
    }
}

// 以下AI写的模板代码:实现自定义错误 todo:添加错误语法的行列提示
#[derive(Debug)]
pub enum ParseError {
    SyntaxError {
        found: Option<char>,
        expected: Option<char>,
        message: &'static str,
    },
    IoError(std::io::Error),
}

impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::SyntaxError {
                found,
                expected,
                message,
            } => {
                write!(f, "Syntax error: {}", message)?;
                if let Some(found) = found {
                    write!(f, " Found '{}'", found)?;
                }
                if let Some(expected) = expected {
                    write!(f, ", expected '{}'", expected)?;
                }
                Ok(())
            }
            ParseError::IoError(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ParseError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

// 实现 From<std::io::Error> 转换
impl From<std::io::Error> for ParseError {
    fn from(err: std::io::Error) -> Self {
        ParseError::IoError(err)
    }
}
