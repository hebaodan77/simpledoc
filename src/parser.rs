use crate::char_width;
use crate::doctype::{Document, Inline, TokenType};

// holy shit没有注释,眼睛都要看花了
pub struct Parser<'a> {
    tokens: Vec<TokenType<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<TokenType<'a>>) -> Self {
        Parser { tokens }
    }

    pub fn parse(self) -> Vec<Document> {
        let mut documents = vec![];
        for token in &self.tokens {
            match token {
                TokenType::Newline => documents.push(Document::Newline),
                TokenType::Paragraph(inline_arr) => {
                    let content = self.parse_inline(&inline_arr);
                    documents.push(Document::Paragraph { content })
                }
                TokenType::Heading(level, inline_arr) => {
                    let content = self.parse_inline(inline_arr);
                    documents.push(Document::Heading {
                        level: *level,
                        content,
                    });
                }
                TokenType::List(list_piece) => {
                    let lines = list_piece.lines();
                    let level: Vec<usize> = lines
                        .clone() // 又被编译器虐了😭
                        .map(|line| line.chars().take_while(|&c| c == ' ').count() / 4)
                        .collect();
                    let number = self.hierarchical_counter(&level);
                    let numbered: Vec<String> = lines
                        .zip(number)
                        .map(|(line, number)| line.replacen('-', &format!("{number}."), 1))
                        .collect();
                    let content = numbered.join("\n");
                    documents.push(Document::List { content })
                }
                TokenType::CodeFence(language, content) => documents.push(Document::CodeBlock {
                    language: language.to_string(),
                    content: content.to_string(),
                }),
                TokenType::BlockQuote(extension, content) => {
                    let content: Vec<String> =
                        content.lines().map(|line| format!("{line}")).collect();
                    documents.push(Document::Quote {
                        extension: extension.to_string(),
                        content: content.join("<br>\n"),
                    })
                }
                TokenType::HorizontalRule => {
                    documents.push(Document::HorizontalRule);
                }
                TokenType::Table(content) => {
                    let mut matrix: Vec<Vec<String>> = content
                        .split('\n')
                        .map(|line| line.split('|').map(|s| s.to_string()).collect())
                        .collect();
                    let row_arr_number = matrix.len();

                    // 获取rows的最长长度
                    let mut row_max_length = matrix[0].len();
                    for row in &matrix[1..] {
                        let row_length = row.len();
                        if row_length > row_max_length {
                            row_max_length = row_length;
                        }
                    }

                    // 补齐matrix
                    for row in &mut matrix {
                        let row_length = row.len();
                        let diff = row_max_length - row_length; // JetBrains AI Assistant真™sb,row_max_length写成row_arr_number,尽给我添乱.上次写成str也是它,连HTML标签闭合都漏写一个/,废物畜生,现在把它关了
                        if diff > 0 {
                            row.extend(vec![String::new(); diff]);
                        }
                    }

                    // 对齐字符
                    for column in 0..row_max_length - 1 {
                        // 获取一列字符串的最大显示宽度
                        let mut max_str_width = char_width::string_width(&matrix[column][0]);
                        for row in 1..row_arr_number {
                            let str = &matrix[column][row];
                            let column_str_width = char_width::string_width(&str);
                            if column_str_width > max_str_width {
                                max_str_width = column_str_width;
                            }
                        }

                        // 填充对齐
                        for row in 0..row_arr_number {
                            let str = &matrix[row][column];
                            let column_str_width = char_width::string_width(&str);
                            let diff = max_str_width - column_str_width;
                            if diff > 0 {
                                matrix[row][column] += &" ".repeat(diff);
                            }
                        }
                    }

                    let content = matrix
                        .iter()
                        .map(|row| row.join("\t\t|")) // 虽然string_width受字体影响大可能有轻微偏移,但是\t\t可以就弥补了
                        .collect::<Vec<String>>()
                        .join("\n");

                    documents.push(Document::Table {
                        content: content.to_string(),
                    })
                }
                TokenType::Align(alignment) => documents.push(Document::Alignment {
                    alignment: *alignment,
                }),
            }
        }
        documents
    }

    /// 使用以下代码用AI翻译而成:
    /// 来源:https://www.acfun.cn/a/ac47459751
    fn hierarchical_counter(&self, level: &[usize]) -> Vec<usize> {
        let mut temp: Vec<usize> = Vec::new(); // 各层计数器
        let mut result: Vec<usize> = Vec::with_capacity(level.len());

        for (i, &depth) in level.iter().enumerate() {
            // 处理层级下降：删除高层的计数器
            if i > 0 && depth < level[i - 1] {
                temp.truncate(depth + 1);
            }

            // 如果当前层级还没有计数器，就扩展
            if temp.len() <= depth {
                for _ in temp.len()..=depth {
                    temp.push(0);
                }
            }

            // 增加当前层级的计数
            temp[depth] += 1;
            result.push(temp[depth]);
        }

        result
    }

    fn parse_inline(&self, inline_arr: &[Inline]) -> String {
        // 以前用Vec<String>+join出现了大量.to_string,现在重构成String,眼睛都不累了
        let mut str = String::new();
        let mut label_closed = vec![];
        for line in inline_arr {
            match line {
                Inline::Text(text) => {
                    str += text;
                }
                Inline::Bold => {
                    str += "<strong>";
                    label_closed.push("</strong>");
                }
                Inline::Italic => {
                    str += "<em>";
                    label_closed.push("</em>");
                }
                Inline::Underline => {
                    str += "<u>";
                    label_closed.push("</u>");
                }
                Inline::Delete => {
                    str += "<del>";
                    label_closed.push("</del>");
                }
                Inline::Link(url) => {
                    str += &format!("<a href=\"{url}\">");
                    label_closed.push("</a>");
                }
                Inline::Image(url) => {
                    str += &format!("<img src=\"{url}\" alt=\"");
                    label_closed.push("\">");
                }
                Inline::Color(color) => {
                    str += &format!("<span style=\"color: {color}\">");
                    label_closed.push("</span>");
                }
                Inline::Background(color) => {
                    str += &format!("<span style=\"background-color: {color}\">");
                    label_closed.push("</span>");
                }
                Inline::End => {
                    str += label_closed.pop().expect("空弹出");
                }
                Inline::Code => {
                    str += "<code>";
                    label_closed.push("</code>");
                }
            }
        }
        str
    }
}
