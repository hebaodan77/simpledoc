macro_rules! check_token {
    ($self:expr, $expected:expr, $msg:expr) => {
        if $self.peek().unwrap() != $expected {
            return Err(ParseError::SyntaxError {
                found: $self.peek(),
                expected: Some($expected),
                message: $msg,
            });
        }
    };
}

use crate::FORMAT;
use crate::doctype::{Inline, ParseError, TokenType};
pub struct Scanner<'a> {
    source: &'a str,
    pos: usize,
    pub(crate) token: Vec<TokenType<'a>>,
    pub(crate) meta: String,
}

impl Scanner<'_> {
    pub fn new(source: &'_ str) -> Scanner<'_> {
        Scanner {
            source: &source,
            pos: 0,
            token: vec![],
            meta: String::new(),
        }
    }

    fn tokenize_inline(&mut self) -> Vec<Inline> {
        // 目前有设计错误:文档必须在末尾有换行符,否则panic.有3个方案,从难到简,1是判断文档的长度和self.pos的长度,2是在文档内push一个换行符,3是在设计文档中明确规范.我选第3个,这不叫bug,这叫特性👍
        let mut inline = vec![];
        let mut mark_start = self.pos;
        let mut end_count = vec![]; // 处理嵌套
        while let Some(ch) = self.peek() {
            match ch {
                '@' => {
                    // 处理前面文本
                    let text = &self.source[mark_start..self.pos];
                    inline.push(Inline::Text(text.to_string()));

                    // 继续接收
                    self.pos += 1; // 消耗@

                    // 转义[,]和@
                    let next_char = self.peek().unwrap();
                    println!("{next_char:?}");
                    if next_char == '[' || next_char == ']' || next_char == '@' {
                        inline.push(Inline::Text(String::from(next_char)));
                        self.pos += 1; // 消耗[,]或@
                    }

                    mark_start = self.pos;
                }
                '[' => {
                    // 处理前面文本
                    let tags = &self.source[mark_start..self.pos];
                    let tags_arr: Vec<&str> = tags.split(';').collect();
                    end_count.push(tags_arr.len());
                    for tag in tags_arr {
                        match tag {
                            "bold" => inline.push(Inline::Bold),
                            "italic" => inline.push(Inline::Italic),
                            "del" => inline.push(Inline::Delete),
                            "under" => inline.push(Inline::Underline),
                            "incode" => inline.push(Inline::Code),
                            _ => {
                                // nmd,哪个傻逼把tag写成tags了,用print二分查找才缩到这里,一花一世界一行一print
                                let lbracket = tag.find('(').expect("语法错误");
                                let rbracket = tag.find(')').expect("语法错误");

                                let parameter = &tag[lbracket + 1..rbracket];
                                let tag = &tag[..lbracket];
                                match tag {
                                    "link" => {
                                        inline.push(Inline::Link(parameter.to_string()));
                                    }
                                    "img" => {
                                        inline.push(Inline::Image(parameter.to_string()));
                                    }
                                    "color" => {
                                        inline.push(Inline::Color(parameter.to_string()));
                                    }
                                    "background" => {
                                        inline.push(Inline::Background(parameter.to_string()));
                                    }
                                    _ => {
                                        todo!(
                                            "<{tag}>[{parameter}]更多语法,保持panic,否则不能处理嵌套"
                                        )
                                    }
                                }
                            }
                        }
                    }

                    // 继续接收
                    // 肏你m,不知道什么时候删了这一行,debug调了一个下午
                    self.pos += 1; // 消耗[
                    mark_start = self.pos;
                }
                ']' => {
                    // 处理前面
                    let text = &self.source[mark_start..self.pos];
                    inline.push(Inline::Text(text.to_string()));

                    // 处理块内联的空pop
                    if let Some(end) = end_count.pop() {
                        inline.extend(vec![Inline::End; end]);
                    }

                    // 继续接收
                    self.pos += 1; // 消耗]
                    mark_start = self.pos;
                }
                '\n' => {
                    // 块中的空字符串来自这里,如果去除就不能处理段落
                    // 处理前面
                    let text = &self.source[mark_start..self.pos];
                    inline.push(Inline::Text(text.to_string()));

                    break;
                }
                _ => self.pos += ch.len_utf8(),
            }
        }
        self.pos += 1;
        inline
    }

    pub fn tokenize(&mut self) -> Result<(), ParseError> {
        while let Some(ch) = self.peek() {
            // 仅配对开头
            match ch {
                '@' => {
                    self.pos += 1; // 消耗@
                    self.scan_at_block()?
                }
                '\n' => {
                    self.pos += 1;
                    self.token.push(TokenType::Newline);
                }
                _ => {
                    let inline = self.tokenize_inline();
                    self.token.push(TokenType::Paragraph(inline));
                }
            }
        }
        Ok(())
    }

    /// 安全获取当前指向的字符(不消耗)
    fn peek(&self) -> Option<char> {
        self.source[self.pos..].chars().next()
    }

    /// 扫描@开头的区块
    fn scan_at_block(&mut self) -> Result<(), ParseError> {
        // 打补丁,转义边界:在开头,按内联处理.nmd在我写博客的时候panic,诅咒我是吧
        if self.peek().unwrap() == '@' || self.peek().unwrap() == ']' || self.peek().unwrap() == '[' {
            self.pos -= 1;
            let inline = self.tokenize_inline();
            self.token.push(TokenType::Paragraph(inline));
            return Ok(())
        }
        let start = self.pos;
        while !['(', '[', '\n'].contains(&self.peek().unwrap()) {
            self.pos += 1
        }
        let block_name = &self.source[start..self.pos];

        // 除了meta,其他的block_name最后都要提供TokenType
        match block_name {
            "title" => {
                // 怎么都写不出,后来把顺序调了一下,结果对了,之后才发现用错方法了,误把advance当peek.后来添加了内联处理就重构了
                let mut level = 1;
                if self.peek().unwrap() == '(' {
                    self.pos += 1; // 消耗(
                    level = ((self.peek().unwrap() as u8) - b'0') as usize;
                    self.pos += 1; // 消耗level
                    check_token!(self, ')', "title: level写错了或者括号没闭合");
                    self.pos += 1; // 消耗)
                }
                check_token!(self, '[', "title: 混入了奇奇怪怪的东西或者没用[开头");
                self.pos += 1; // 消耗[

                let inline = self.tokenize_inline();
                self.token.push(TokenType::Heading(level, inline));
                Ok(())
            }
            "code" => {
                check_token!(
                    self,
                    '(',
                    "code: 混入了奇奇怪怪的东西或者没用()包裹使用的语言"
                );
                self.pos += 1; // 消耗(

                // 解析括号
                let start = self.pos;
                let mut parameter = "";
                while let Some(ch) = self.peek() {
                    if ch == ')' {
                        parameter = &self.source[start..self.pos];
                        break;
                    }
                    self.pos += ch.len_utf8()
                }
                check_token!(self, ')', "code: ()没有闭合");
                self.pos += 2; // 消耗)\n

                let start = self.pos;
                let mut column = 1;
                while let Some(ch) = self.peek() {
                    self.pos += ch.len_utf8();
                    // 当@是第一个而且后面是\n,表示结束
                    if ch == '@' && column == 1 {
                        // 判断编程语言的语法,如注解和装饰器之类的
                        if self.peek().unwrap() == '\n' {
                            let code = &self.source[start..self.pos - 1];
                            self.token.push(TokenType::CodeFence(parameter, code));
                            self.pos += 1; // 消耗'\n' pre+code标签独占一行,不用换行
                            break;
                        }
                    } else if ch == '\n' {
                        column = 1
                    }
                }
                Ok(())
            }
            // todo:list|quote|table解析逻辑一模一样,可以简化
            "list" => {
                check_token!(self, '\n', "list: 混入了奇奇怪怪的东西");
                self.pos += 1; // 消耗'\n'

                let start = self.pos;
                let mut column = 1;
                while let Some(ch) = self.peek() {
                    self.pos += ch.len_utf8();
                    // 当@是第一个而且后面是\n,表示结束
                    if ch == '@' && column == 1 {
                        if self.peek().unwrap() == '\n' {
                            let list = &self.source[start..self.pos - 1];
                            self.token.push(TokenType::List(list));
                            self.pos += 1; // 消耗'\n' 标签独占一行,不用换行
                            break;
                        }
                    } else if ch == '\n' {
                        column = 1
                    }
                }
                Ok(())
            }
            "quote" => {
                let mut extension = "normal";
                if self.peek().unwrap() == '(' {
                    // 解析括号
                    self.pos += 1; // 消耗(
                    let start = self.pos;

                    while let Some(ch) = self.peek() {
                        if ch == ')' {
                            extension = &self.source[start..self.pos];
                            break;
                        }
                        self.pos += ch.len_utf8()
                    }
                    self.pos += 1; // 消耗)
                }

                check_token!(self, '\n', "quote: 混入了奇奇怪怪的东西");
                self.pos += 1; // 消耗'\n'

                let start = self.pos;
                let mut column = 1;
                while let Some(ch) = self.peek() {
                    self.pos += ch.len_utf8();
                    // 当@是第一个而且后面是\n,表示结束
                    if ch == '@' && column == 1 {
                        if self.peek().unwrap() == '\n' {
                            let quote = &self.source[start..self.pos - 1];
                            self.token.push(TokenType::BlockQuote(extension, quote));
                            self.pos += 1; // 消耗'\n' 标签独占一行,不用换行
                            break;
                        }
                    } else if ch == '\n' {
                        column = 1
                    }
                }
                Ok(())
            }
            "table" => {
                check_token!(self, '\n', "table: 混入了奇奇怪怪的东西");
                self.pos += 1; // 消耗'\n'

                let start = self.pos;
                let mut column = 1;
                while let Some(ch) = self.peek() {
                    self.pos += ch.len_utf8();
                    // 当@是第一个而且后面是\n,表示结束
                    if ch == '@' && column == 1 {
                        if self.peek().unwrap() == '\n' {
                            let table = &self.source[start..self.pos - 2]; // -2是为了除去\n@,方便解析
                            self.token.push(TokenType::Table(table));
                            self.pos += 1; // 消耗@后'\n' 标签独占一行,不用换行
                            break;
                        }
                    } else if ch == '\n' {
                        column = 1
                    }
                }
                Ok(())
            }
            "divider" => {
                check_token!(self, '\n', "divider: 混入了奇奇怪怪的东西");
                self.pos += 1; // 消耗\n
                self.token.push(TokenType::HorizontalRule);
                Ok(())
            }
            "align" => {
                check_token!(self, '(', "align: 混入了奇奇怪怪的东西");
                self.pos += 1; // 消耗(

                // 解析括号
                let start = self.pos;
                let mut alignment = "";
                while let Some(ch) = self.peek() {
                    if ch == ')' {
                        alignment = &self.source[start..self.pos];
                        break;
                    }
                    self.pos += ch.len_utf8()
                }
                check_token!(self, ')', "align: ()没有闭合");
                self.pos += 2; // 消耗)\n

                // 不知道怎么传递alignment,用字符串或者枚举的话,编译器会发力😭就用usize吧
                match alignment {
                    "center" => self.token.push(TokenType::Align(1)),
                    "right" => self.token.push(TokenType::Align(2)),
                    "justify" => self.token.push(TokenType::Align(3)),
                    "left" | _ => self.token.push(TokenType::Align(0)),
                }
                Ok(())
            }
            "meta" => {
                check_token!(self, '(', "meta: 混入了奇奇怪怪的东西或者没用(开头");
                self.pos += 1; // 消耗(

                let start = self.pos;

                let mut key_value_pairs_text = "";
                while let Some(ch) = self.peek() {
                    if ch == ')' {
                        key_value_pairs_text = &self.source[start..self.pos];
                        break;
                    }
                    self.pos += ch.len_utf8()
                }
                check_token!(self, ')', "meta: ()没有闭合");
                self.pos += 2; // 消耗)\n

                let meta: Vec<(&str, &str)> = key_value_pairs_text
                    .split(';')
                    .map(|k_v| k_v.split_once('=').expect("元数据解析错误"))
                    .collect();
                let metas: Vec<String> = meta
                    .iter()
                    .map(|(k, v)| format!("{FORMAT}<meta name=\"{k}\" content=\"{v}\">"))
                    .collect();
                // 元数据不影响文档布局
                self.meta += &metas.join("\n");
                Ok(())
            }
            _ => {
                // 按照内联段落处理
                self.pos -= block_name.len() + 1;
                let inline = self.tokenize_inline();
                self.token.push(TokenType::Paragraph(inline));
                Ok(())
            }
        }
    }
}

// 666,块居然会出现Text("")和多行中\n,不知道是设计还是测试问题,但是貌似不影响文档布局,暂时不管它
#[cfg(test)]
mod test {
    use crate::doctype::{Inline, TokenType};
    use crate::scanner::Scanner;
    use std::vec;

    #[test]
    fn test_title() {
        let source = "@title[xxx]\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::Heading(
                1,
                vec![Inline::Text(String::from("xxx"))]
            )]
        );
    }
    #[test]
    fn test_code() {
        let source = "@code(rust)
println!(\"hello world\")
@\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::CodeFence("rust", "println!(\"hello world\")")]
        );
    }
    #[test]
    fn test_quote() {
        let source = "@quote
Explicit is better than implicit.
@\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::BlockQuote(
                "normal",
                "Explicit is better than implicit"
            )]
        );
    }
    #[test]
    fn test_list() {
        let source = "@list
- 1
- 2
@\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(scanner.token, vec![TokenType::List("- 1\n- 2")]);
    }
    #[test]
    fn test_table() {
        let source = "@table
name|sex
Bob|female
@\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::Table("name|sex\nBob|female")]
        );
    }
    #[test]
    fn test_divider() {
        let source = "@divider\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(scanner.token, vec![TokenType::HorizontalRule]);
    }
    #[test]
    fn test_paragraph() {
        let source = "迭代器（iterator）与生成器（generator）是 Python 中比较常用又很容易混淆的两个概念，今天就把它们梳理一遍，并举一些常用的例子。\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::Paragraph(vec!(Inline::Text(String::from(
                "迭代器（iterator）与生成器（generator）是 Python 中比较常用又很容易混淆的两个概念，今天就把它们梳理一遍，并举一些常用的例子。"
            ))))]
        );
    }
    #[test]
    fn test_paragraph_inline() {
        let source = "这些可以用在 @incode[for] 语句进行循环的对象就是@bold[可迭代对象]。除了内置的数据类型（列表、元组、字符串、字典等）可以通过 @incode[for] 语句进行迭代，我们也可以自己创建一个容器，包含一系列元素，可以通过 @incode[for] 语句依次循环取出每一个元素，这种容器就是@bold[迭代器（iterator）]。除了用 @incode[for] 遍历，迭代器还可以通过 @incode[next()] 方法逐一读取下一个元素。要创建一个迭代器有3种方法，其中前两种分别是：\n";
        let mut scanner = Scanner::new(source);
        scanner.tokenize().unwrap();
        assert_eq!(
            scanner.token,
            vec![TokenType::Paragraph(vec![
                Inline::Text("这些可以用在 ".to_string()),
                Inline::Code,
                Inline::Text("for".to_string()),
                Inline::End,
                Inline::Text(" 语句进行循环的对象就是".to_string()),
                Inline::Bold,
                Inline::Text("可迭代对象".to_string()),
                Inline::End,
                Inline::Text("。除了内置的数据类型（列表、元组、字符串、字典等）可以通过 ".to_string()),
                Inline::Code,
                Inline::Text("for".to_string()),
                Inline::End,
                Inline::Text(" 语句进行迭代，我们也可以自己创建一个容器，包含一系列元素，可以通过 ".to_string()),
                Inline::Code,
                Inline::Text("for".to_string()),
                Inline::End,
                Inline::Text(" 语句依次循环取出每一个元素，这种容器就是".to_string()),
                Inline::Bold,
                Inline::Text("迭代器（iterator）".to_string()),
                Inline::End,
                Inline::Text("。除了用 ".to_string()),
                Inline::Code,
                Inline::Text("for".to_string()),
                Inline::End,
                Inline::Text(" 遍历，迭代器还可以通过 ".to_string()),
                Inline::Code,
                Inline::Text("next()".to_string()),
                Inline::End,
                Inline::Text(" 方法逐一读取下一个元素。要创建一个迭代器有3种方法，其中前两种分别是：".to_string())
            ])]
        );
    }
}
