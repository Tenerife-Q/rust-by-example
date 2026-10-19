// ch19_std_library_types/src/bin/04_literals_escapes.rs

use std::str;

fn main() {
    // ==========================================
    // 第一部分：字符与字符串字面量转义 (Escapes)
    // ==========================================
    
    // 【底层编译期解密：\x 十六进制转义】
    // \x52 = 'R', \x75 = 'u', \x73 = 's', \x74 = 't'
    // 编译器在编译期直接将其解析为 ASCII 字符 "Rust!"
    let byte_escape = "I'm writing \x52\x75\x73\x74!";
    println!("What are you doing\x3F (\\x3F means ?) {}", byte_escape);

    // 【Unicode 码点转义】：
    // \u{211D} 代表数学符号 "ℝ" (双线大写字母 R)
    // 编译器将其编码为 3 字节 UTF-8：[0xE2, 0x84, 0x9D]
    let unicode_codepoint = "\u{211D}";
    let character_name = "\"DOUBLE-STRUCK CAPITAL R\"";
    println!("Unicode character {} (U+211D) is called {}",
             unicode_codepoint, character_name);

    // 【跨行字符串与反斜杠折叠】：
    // 1. 普通换行会原样保留换行符与后续缩进。
    // 2. 行末的 `\` 会吞噬掉换行符以及下一行开头所有的空格/制表符！
    let long_string = "String literals
can span multiple lines.
The linebreak and indentation here ->\
<- can be escaped too!";
    println!("{}", long_string);

    // ==========================================
    // 第二部分：原始字符串字面量 (Raw Strings)
    // ==========================================
    
    // `r"..."`：在原始字符串中，任何转义字符均失效，反斜杠就是字面意义上的反斜杠
    let raw_str = r"Escapes don't work here: \x3F \u{211D}";
    println!("{}", raw_str);

    // 【带界定符的原始字符串】：
    // 当内部需要出现双引号 `"` 时，在外层加上一对 `#`（即 `r#"..."#`），无需使用 `\"`
    let quotes = r#"And then I said: "There is no escape!""#;
    println!("{}", quotes);

    // 【更多井号平衡机制】：
    // 如果字符串内容本身恰好包含 `"#`，可以通过增加外部 `#` 的数量（最多 255 个）来解决
    let longer_delimiter = r###"A string with "# in it. And even "##!"###;
    println!("{}", longer_delimiter);

    // ==========================================
    // 第三部分：字节串字面量与非 UTF-8 处理 (Byte Strings)
    // ==========================================

    // 【类型差异与内存本质】：
    // `bytestring` 的类型是 `&[u8; 21]`，而不是 `&str`！
    // 它是固定长度的二进制字节数组切片，在栈上只占 8 字节（胖指针只针对动态切片 &[u8]，
    // 而 &[u8; 21] 长度已知，因此是瘦指针 Thin Pointer）。
    let bytestring: &[u8; 21] = b"this is a byte string";
    
    // 字节数组没有实现 `Display` trait，只能用 `{:?}` 进行 Debug 打印（输出每个字节的整数或 ASCII 形式）
    println!("A byte string: {:?}", bytestring);

    // 字节串中支持 \x 转义，但不支持 \u Unicode 码点转义（因为 Unicode 需要 UTF-8 编码，而字节串只关心裸字节）
    let escaped = b"\x52\x75\x73\x74 as bytes";
    // let escaped = b"\u{211D} is not allowed"; // 编译报错：byte strings cannot contain unicode escapes
    println!("Some escaped bytes: {:?}", escaped);

    // 原始字节串（Raw Byte String）
    let raw_bytestring = br"\u{211D} is not escaped here";
    println!("{:?}", raw_bytestring);

    // 【字节数组转换为 &str：显式校验边界】
    // `str::from_utf8` 会线性扫描字节序列：
    // 若每个字节都符合 UTF-8 编码规范，则返回 Ok(&str)；
    // 这一步零堆内存拷贝，仅仅是对原数组借用并改变类型标签。
    if let Ok(my_str) = str::from_utf8(raw_bytestring) {
        println!("And the same as text: '{}'", my_str);
    }

    let _quotes = br#"You can also use "fancier" formatting, \
like with normal raw strings"#;

    // 【非 UTF-8 字节串（例如日文 Shift-JIS 编码）】
    // 这里的字节序列并非合法的 UTF-8（\x82 是非法的 UTF-8 起始前缀）
    let shift_jis = b"\x82\xe6\x82\xa8\x82\xb1\x82\xbb"; // "ようこそ" in Shift_JIS

    // 尝试将非 UTF-8 字节转换为 &str，转换将返回 Err，从而保障内存安全
    match str::from_utf8(shift_jis) {
        Ok(my_str) => println!("Conversion successful: '{}'", my_str),
        Err(e) => println!("Conversion failed: {:?}", e),
    };
}