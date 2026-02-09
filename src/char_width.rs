/// 获取字符的显示宽度（基于 Unicode 标准）
/// 返回：0（零宽度字符），1（半角字符），2（全角字符）
/// 由AI编写
/// 获取字符的显示宽度（基于 Unicode 标准）
/// 返回：0（零宽度字符），1（半角字符），2（全角字符）
pub fn char_width(c: char) -> usize {
    let cp = c as u32;

    // 0. 零宽度字符（组合标记、控制字符等）
    if is_zero_width(cp) {
        return 0;
    }

    // 1. ASCII 字符
    if cp <= 0x7F {
        return 1;
    }

    // 2. 半角片假名等特殊半角字符
    if is_half_width_kana(cp) {
        return 1;
    }

    // 3. 全角字符范围
    if is_full_width(cp) {
        return 2;
    }

    // 4. 默认情况（通常为 1，但有一些特殊考虑）
    default_width(cp)
}

/// 检查是否为零宽度字符
fn is_zero_width(cp: u32) -> bool {
    match cp {
        // 组合字符（Combining Marks）
        0x0300..=0x036F |  // 组合附加符号
        0x1AB0..=0x1AFF |  // 扩展组合标记
        0x1DC0..=0x1DFF |  // 补充组合标记
        0x20D0..=0x20FF |  // 符号组合标记
        0xFE20..=0xFE2F |  // 组合半标记

        // 控制字符
        0x0000..=0x001F |  // C0 控制字符
        0x007F..=0x009F |  // C1 控制字符

        // 格式字符
        0x200B |            // 零宽度空格
        0x200C |            // 零宽度非连接符
        0x200D |            // 零宽度连接符
        0x200E |            // 左至右标记
        0x200F |            // 右至左标记
        0x2060..=0x206F |  // 不可见运算符
        0xFEFF |            // 零宽度非断空格
        0xFFF9..=0xFFFB |  // 交错注释控制
        0xE0000..=0xE0FFF  // 标签区域
        => true,

        _ => false,
    }
}

/// 检查是否为全角字符
fn is_full_width(cp: u32) -> bool {
    match cp {
        // 全角数字和字母
        0xFF10..=0xFF19 |  // 全角数字 0-9
        0xFF21..=0xFF3A |  // 全角大写字母 A-Z
        0xFF41..=0xFF5A |  // 全角小写字母 a-z

        // 其他全角字符
        0x3000 |            // 全角空格
        0xFFE5 |            // 全角人民币/日元符号

        // CJK 标点符号和符号
        0x3000..=0x303F |  // CJK 符号和标点
        0xFF01..=0xFF60 |  // 全角ASCII变体（注意：0xFF61开始是半角片假名）
        0xFFE0..=0xFFE6 |  // 全角符号

        // CJK 统一表意文字
        0x4E00..=0x9FFF |  // CJK 统一表意文字
        0x3400..=0x4DBF |  // CJK 统一表意文字扩展A
        0x20000..=0x2A6DF | // CJK 统一表意文字扩展B
        0x2A700..=0x2B73F | // CJK 统一表意文字扩展C
        0x2B740..=0x2B81F | // CJK 统一表意文字扩展D
        0x2B820..=0x2CEAF | // CJK 统一表意文字扩展E
        0xF900..=0xFAFF |  // CJK 兼容表意文字

        // 平假名和片假名
        0x3040..=0x309F |  // 平假名
        0x30A0..=0x30FF |  // 片假名
        0x31F0..=0x31FF |  // 片假名扩展

        // 韩文
        0x1100..=0x11FF |  // 韩文字母
        0x3130..=0x318F |  // 韩文兼容字母
        0xAC00..=0xD7AF |  // 韩文音节

        // 表情符号（大部分是全角的）
        0x1F300..=0x1F5FF | // 杂项符号和象形文字
        0x1F600..=0x1F64F | // 表情符号
        0x1F680..=0x1F6FF | // 交通和地图符号
        0x1F700..=0x1F77F | // 炼金术符号
        0x1F780..=0x1F7FF | // 几何形状扩展
        0x1F800..=0x1F8FF | // 补充箭头-C
        0x1F900..=0x1F9FF | // 补充符号和象形文字
        0x1FA00..=0x1FA6F | // 棋类符号
        0x1FA70..=0x1FAFF | // 符号和象形文字扩展-A

        // 全角表格符号
        0x2500..=0x257F |  // 制表符
        0x2580..=0x259F |  // 方块元素
        0x25A0..=0x25FF |  // 几何形状

        // 全角数学符号
        0x2200..=0x22FF |  // 数学运算符
        0x2A00..=0x2AFF    // 补充数学运算符
        => true,

        _ => false,
    }
}

/// 检查是否为半角片假名等特殊半角字符
fn is_half_width_kana(cp: u32) -> bool {
    match cp {
        // 半角片假名 (0xFF61-0xFF9F)
        0xFF61..=0xFF9F |
        // 半角韩文字母 (0xFFA0-0xFFDC)
        0xFFA0..=0xFFDC |
        // 其他已知的半角字符
        0xFFE8..=0xFFEE
        => true,

        _ => false,
    }
}

/// 默认宽度判断
fn default_width(cp: u32) -> usize {
    // 对于大多数其他字符，默认为 1

    // 一些特殊范围通常为全角
    if (0x2600..=0x27BF).contains(&cp) ||  // 杂项符号
        (0x1F000..=0x1F02F).contains(&cp)
    // 麻将、多米诺骨牌符号
    {
        return 2;
    }

    // 默认为半角
    1
}

/// 获取字符串的显示宽度
pub fn string_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

// 测试函数
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_width() {
        // 半角字符
        assert_eq!(char_width('a'), 1);
        assert_eq!(char_width('A'), 1);
        assert_eq!(char_width('1'), 1);
        assert_eq!(char_width(' '), 1);
        assert_eq!(char_width('!'), 1);

        // 全角字符
        assert_eq!(char_width('中'), 2);
        assert_eq!(char_width('文'), 2);
        assert_eq!(char_width('あ'), 2); // 平假名
        assert_eq!(char_width('ア'), 2); // 片假名
        assert_eq!(char_width('가'), 2); // 韩文
        assert_eq!(char_width('　'), 2); // 全角空格

        // 零宽度字符
        assert_eq!(char_width('\u{200B}'), 0); // 零宽度空格
        assert_eq!(char_width('\u{0301}'), 0); // 组合重音

        // 特殊字符
        assert_eq!(char_width('☆'), 2); // 全角星
        assert_eq!(char_width('★'), 2);
        assert_eq!(char_width('❤'), 2); // 通常全角

        // 表情符号
        assert_eq!(char_width('😀'), 2); // 表情符号通常为全角
        assert_eq!(char_width('🎉'), 2);
    }

    #[test]
    fn test_string_width() {
        assert_eq!(string_width("hello"), 5);
        assert_eq!(string_width("hello 世界"), 10); // "hello " = 6, "世界" = 4
        assert_eq!(string_width("Rust编程"), 8); // "Rust" = 4, "编程" = 4
        assert_eq!(string_width("a\u{0301}"), 1); // 带重音的a
        assert_eq!(string_width("测试🌟测试"), 10); // 每个汉字2，星星2
    }

    #[test]
    fn test_edge_cases() {
        // 控制字符
        assert_eq!(char_width('\n'), 0);
        assert_eq!(char_width('\t'), 0);
        assert_eq!(char_width('\r'), 0);

        // 全角符号
        assert_eq!(char_width('￥'), 2); // 全角日元符号
        assert_eq!(char_width('＄'), 2); // 全角美元符号
        assert_eq!(char_width('＋'), 2); // 全角加号

        // 半角片假名
        assert_eq!(char_width('ｱ'), 1); // 半角片假名
        assert_eq!(char_width('ｶ'), 1);
    }
}
