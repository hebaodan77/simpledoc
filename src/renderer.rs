use crate::FORMAT;
use crate::doctype::{Alignment, Document};

pub struct HtmlRenderer {
    text_align: Alignment,
}

impl HtmlRenderer {
    pub fn new() -> Self {
        HtmlRenderer {
            text_align: Alignment::Left,
        }
    }

    pub fn render(&mut self, meta: String, documents: Vec<Document>) -> String {
        let mut body = String::new();

        // 渲染文档内容
        for doc in documents {
            match doc {
                Document::Heading { level, content } => {
                    let block = format!(
                        "{FORMAT}<h{level} style=\"text-align: {};\">{content}</h{level}>\n",
                        self.text_align
                    );
                    body += &block
                }
                Document::Paragraph { content } => {
                    let block = format!(
                        "{FORMAT}<p style=\"text-align: {};\">{content}</p>\n",
                        self.text_align
                    );
                    body += &block
                }
                Document::List { content } => {
                    let block = format!("{FORMAT}<pre>{content}</pre>\n");
                    body += &block
                }
                Document::CodeBlock { language, content } => {
                    let block = format!(
                        "{FORMAT}<pre><code class=\"{language}\">\n{content}</code></pre>\n"
                    );
                    body += &block
                }
                Document::Quote { extension, content } => {
                    let block = format!(
                        "{FORMAT}<blockquote class=\"{extension}\">\n{content}</blockquote>\n"
                    );
                    body += &block
                }
                Document::Table { content } => {
                    let block = format!("{FORMAT}<pre>\n{content}</pre>\n");
                    body += &block
                }
                Document::HorizontalRule => body += "        <hr>\n",
                Document::Newline => body += "        <br>\n",
                Document::Alignment { alignment } => {
                    // 虽然不太优雅,但是简单能跑😅
                    match alignment {
                        0 => self.text_align = Alignment::Left,
                        1 => self.text_align = Alignment::Center,
                        2 => self.text_align = Alignment::Right,
                        3 => self.text_align = Alignment::Justify,
                        _ => panic!("经过scanner和parser,不可能跑到这里🤔"),
                    }
                }
            }
        }

        // AI生成的.Ctrl + R太爽了
        format!(
            "<!DOCTYPE html>
<html lang=\"zh-CN\">
<head>
    <meta charset=\"UTF-8\">
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">
{meta}
    <title>简约开发文档样式</title>
    <style>
        /* 基础重置和排版 */
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            background-color: #fefefe;
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
            word-wrap: break-word;
        }}

        /* 标题样式 - 清晰的层级 */
        h1 {{
            font-size: 2.2rem;
            font-weight: 600;
            margin: 2rem 0 1.5rem;
            padding-bottom: 0.5rem;
            border-bottom: 2px solid #eaeaea;
            color: #222;
        }}

        h2 {{
            font-size: 1.8rem;
            font-weight: 500;
            margin: 2rem 0 1rem;
            color: #2c3e50;
        }}

        h3 {{
            font-size: 1.4rem;
            font-weight: 500;
            margin: 1.5rem 0 0.8rem;
            color: #34495e;
        }}

        /* 段落和文本样式 */
        p {{
            margin: 1rem 0;
            text-align: justify;
        }}

        /* 代码块样式 - 高可读性 */
        pre {{
            background-color: #f8f9fa;
            border: 1px solid #eaeaea;
            border-radius: 4px;
            padding: 1.2rem;
            margin: 1.5rem 0;
            overflow-x: auto;
            font-family: \"SFMono-Regular\", Consolas, \"Liberation Mono\", Menlo, monospace;
            font-size: 0.95rem;
            line-height: 1.5;
        }}

        code {{
            font-family: \"SFMono-Regular\", Consolas, \"Liberation Mono\", Menlo, monospace;
            font-size: 0.9em;
            background-color: #f1f3f4;
            padding: 0.2em 0.4em;
            border-radius: 3px;
            color: #d63200;
        }}

        pre code {{
            background-color: transparent;
            padding: 0;
            border-radius: 0;
            color: #333;
            font-size: 0.9rem;
        }}

        /* 内联文本样式 - 清晰的功能区分 */
        strong {{
            font-weight: 600;
            color: #222;
        }}

        em {{
            font-style: italic;
            color: #555;
        }}

        s {{
            text-decoration: line-through;
            color: #888;
        }}

        u {{
            text-decoration: underline;
            text-decoration-skip-ink: auto;
            color: #0066cc;
        }}

        /* 链接样式 - 明显的交互元素 */
        a {{
            color: #0066cc;
            text-decoration: none;
            border-bottom: 1px solid rgba(0, 102, 204, 0.2);
            transition: all 0.2s ease;
        }}

        a:hover {{
            color: #004d99;
            border-bottom-color: rgba(0, 102, 204, 0.5);
        }}

        /* 图片样式 - 适当约束和描述 */
        img {{
            max-width: 100%;
            height: auto;
            display: block;
            margin: 1.5rem auto;
            border-radius: 4px;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        }}

        blockquote {{
            margin: 1.5rem 0;
            padding: 0.8rem 0 0.8rem 1.5rem;
            color: #555;
            background-color: #fafafa;
            font-style: italic;
            line-height: 1.7;
        }}

        blockquote::before {{
            font-size: 2rem;
            margin-right: 0.5rem;
            vertical-align: middle;
        }}

        /* 引用块样式 - 突出显示 */
        .normal {{
            border-left: 4px solid #ddd;
        }}

        .normal::before {{
            content: \"“\";
            color: #ccc;
        }}

        .waring {{
            border-left: 4px solid #f00;
        }}

        .waring::before {{
            content: \"!\";
            color: #f00;
        }}

        .warning {{
            border-left: 4px solid #f00;
            background-color: #fff5f5;
            padding: 12px 15px;
            margin: 15px 0;
            border-radius: 0 4px 4px 0;
        }}

        .warning::before {{
            content: \"⚠️ Warning\";
            font-weight: bold;
            color: #f00;
            display: block;
            margin-bottom: 8px;
        }}

        /* 新增：提示样式 */
        .tip {{
            border-left: 4px solid #07c160;
            background-color: #f0fff8;
            padding: 12px 15px;
            margin: 15px 0;
            border-radius: 0 4px 4px 0;
        }}

        .tip::before {{
            content: \"💡 Tip\";
            font-weight: bold;
            color: #07c160;
            display: block;
            margin-bottom: 8px;
        }}

        /* 新增：重要样式 */
        .important {{
            border-left: 4px solid #ff9800;
            background-color: #fff8f0;
            padding: 12px 15px;
            margin: 15px 0;
            border-radius: 0 4px 4px 0;
        }}

        .important::before {{
            content: \"❗ Important\";
            font-weight: bold;
            color: #ff9800;
            display: block;
            margin-bottom: 8px;
        }}

        /* 新增：警告样式 */
        .caution {{
            border-left: 4px solid #ffc107;
            background-color: #fffff0;
            padding: 12px 15px;
            margin: 15px 0;
            border-radius: 0 4px 4px 0;
        }}

        .caution::before {{
            content: \"🔸 Caution\";
            font-weight: bold;
            color: #ff9800;
            display: block;
            margin-bottom: 8px;
        }}

        /* 列表样式 */
        ul, ol {{
            margin: 1rem 0;
            padding-left: 1.8rem;
        }}

        li {{
            margin: 0.5rem 0;
        }}

        /* 表格样式 */
        table {{
            width: 100%;
            border-collapse: collapse;
            margin: 1.5rem 0;
            font-size: 0.95rem;
        }}

        th, td {{
            padding: 0.75rem;
            border: 1px solid #eaeaea;
            text-align: left;
        }}

        th {{
            background-color: #f8f9fa;
            font-weight: 600;
        }}

        tr:nth-child(even) {{
            background-color: #fafafa;
        }}

        /* 响应式调整 */
        @media (max-width: 768px) {{
            body {{
                padding: 15px;
            }}

            h1 {{
                font-size: 1.8rem;
            }}

            h2 {{
                font-size: 1.5rem;
            }}

            h3 {{
                font-size: 1.2rem;
            }}
        }}

        /* 打印样式 */
        @media print {{
            body {{
                color: #000;
                background: #fff;
                font-size: 12pt;
            }}

            a {{
                color: #000;
                text-decoration: underline;
            }}

            pre, blockquote {{
                page-break-inside: avoid;
            }}
        }}
    </style>
</head>
<body>
{body}
    <script>
        // 为所有代码块添加复制按钮
        document.addEventListener('DOMContentLoaded', function() {{
            const codeBlocks = document.querySelectorAll('pre');

            codeBlocks.forEach((block) => {{
                const button = document.createElement('button');
                button.className = 'copy-button';
                button.textContent = '复制';
                button.style.cssText = `
                    position: absolute;
                    top: 5px;
                    right: 5px;
                    background: #f1f3f4;
                    border: 1px solid #ddd;
                    border-radius: 3px;
                    padding: 3px 8px;
                    font-size: 0.8rem;
                    cursor: pointer;
                    opacity: 0.7;
                    transition: opacity 0.2s;
                `;

                block.style.position = 'relative';
                block.appendChild(button);

                button.addEventListener('click', () => {{
                    const code = block.querySelector('code').textContent;
                    navigator.clipboard.writeText(code).then(() => {{
                        button.textContent = '已复制!';
                        setTimeout(() => {{
                            button.textContent = '复制';
                        }}, 2000);
                    }});
                }});

                block.addEventListener('mouseenter', () => {{
                    button.style.opacity = '1';
                }});

                block.addEventListener('mouseleave', () => {{
                    button.style.opacity = '0.7';
                }});
            }});
        }});
    </script>
</body>
</html>"
        )
    }
}
