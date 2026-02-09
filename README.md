# simpledoc

一个轻量级的文档标记语言解析器，使用 Rust 实现。将简单的标记文本转换为美观的 HTML 文档。

## 特性

- **语法**:以 `@` 开头的语法
- **中文**:支持全角字符和中文排版
- **输出**:生成AI写的的HTML
- **移动**:自适应各种屏幕尺寸
- **代码**:支持代码块和复制功能
- **安全**:自动 HTML 转义，防止 XSS 攻击
- **Rust**:🦀

## 语法示例

### 基础语法

```text
@title[文档标题]

这是一个普通段落，演示段落功能。

@bold[粗体文本]、@italic[斜体文本]和@bold;italic[粗斜体文本]
```

### 完整示例

查看 `text.txt` 文件获取完整语法示例，或运行：
```bash
cargo run -- test.txt
```

## 使用

### 构建项目

```bash
git clone https://github.com/hebaodan77/simpledoc
cd simpledoc
cargo build --release
```

### 基本使用

```bash
# 解析文档并生成 HTML
cargo run -- 文档.txt

# 或者直接使用编译后的可执行文件
./target/release/simpledoc 文档.txt

# 输出将保存为 output.html
```

## 语法参考

### 区块元素

| 语法                    | 描述        | 示例                          |
|-----------------------|-----------|-----------------------------|
| `@title[内容]`          | 标题 (默认h1) | `@title[欢迎使用]`              |
| `@title(2)[内容]`       | 指定级别标题    | `@title(2)[二级标题]`           |
| `@code(python) ... @` | 代码块       | 见下文                         |
| `@quote ... @`        | 引用块       | `@quote\n内容\n@`             |
| `@list ... @`         | 列表        | `- 项目1\n- 项目2`              |
| `@table ... @`        | 表格        | `标题\|内容`                    |
| `@divider`            | 分隔线       | `<hr>`                      |
| `@align(center)`      | 文本对齐      | `left/center/right/justify` |

### 内联元素

| 语法                      | 描述   | 示例                        |
|-------------------------|------|---------------------------|
| `@bold[文本]`             | 粗体   | `@bold[重要]`               |
| `@italic[文本]`           | 斜体   | `@italic[强调]`             |
| `@del[文本]`              | 删除线  | `@del[过时]`                |
| `@under[文本]`            | 下划线  | `@under[注意]`              |
| `@incode[代码]`           | 行内代码 | `@incode[print()]`        |
| `@link(url)[文本]`        | 超链接  | `@link(https://...)[链接]`  |
| `@img(url)[描述]`         | 图片   | `@img(image.jpg)[图片]`     |
| `@color(red)[文本]`       | 文字颜色 | `@color(#ff0000)[红色]`     |
| `@background(#eee)[文本]` | 背景色  | `@background(yellow)[高亮]` |

### 组合与嵌套

```text
@bold;color(blue)[组合样式]
@under[嵌套@bold[粗体]示例]
```

### 特殊功能

```text
@meta(title=文档;author=作者)
@[转义左方括号] @]转义右方括号]
```

## 项目结构

```
simpledoc/
├── src/
│   ├── main.rs          # 命令行入口
│   ├── lib.rs           # 主库入口
│   ├── doctype.rs       # 数据类型定义
│   ├── scanner.rs       # 词法分析器
│   ├── parser.rs        # 语法分析器
│   ├── renderer.rs      # HTML渲染器
│   └── char_width.rs    # 字符宽度计算
├── Cargo.toml           # Rust项目配置
├── text.txt            # 示例文档
├── output.html         # 生成的HTML
└── design.md           # 语法设计文档
```

## 项目

### 添加新语法

1. `scanner.rs` token 识别逻辑
2. `parser.rs` 解析逻辑
3. `renderer.rs` 渲染逻辑
4. `design.md` 设计文档

### 运行测试

```bash
cargo test
```

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License

## 相关文件

- [语法设计文档](design.md) - 详细的语法规范
- [示例输入](test.txt) - 完整的语法示例
- [输出示例](output.html) - 生成的 HTML 文件

---

**提示**：文档末尾需要有一个换行符作为结束标记，这是设计的特性而不是bug。