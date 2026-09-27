//! 3.2.3 C-like enums (类 C 枚举)
//! 运行命令：cargo run -p ch03_custom_types --bin 05_enum_c_like
//! 静态分析：cargo clippy -p ch03_custom_types --bin 05_enum_c_like

#![allow(dead_code)]

// 1. 隐式判别值的枚举：未指定数值时，从 0 开始逐个递增
enum Number {
    Zero, // 判别值为 0
    One,  // 判别值为 1
    Two,  // 判别值为 2
}

// 2. 显式判别值的枚举：显式赋予十六进制或十进制整数值
enum Color {
    Red = 0xff0000,   // 显式赋值 16711680 (0xff0000)
    Green = 0x00ff00, // 显式赋值 65280 (0x00ff00)
    Blue = 0x0000ff,  // 显式赋值 255 (0x0000ff)
}

// 练习 2 验证：观察未显式赋值变体的自动递增机制
enum CustomNum {
    First = 10, // 显式赋值 10
    Second,     // 未赋值：自动在前一个变体基础上 +1，变为 11
    Third = 30, // 显式重置为 30
    Fourth,     // 未赋值：自动在前一个变体基础上 +1，变为 31
}

fn main() {
    // === 1. 枚举通过 `as` 安全强转为整数 ===
    // 理由：每个枚举变体都有确定且合法的整数表示，因此 Enum -> Integer 100% 安全
    println!("zero is {}", Number::Zero as i32);
    println!("one is {}", Number::One as i32);

    // === 2. 16 进制颜色值的格式化打印 ===
    // `:06x` 表示输出为 16 进制小写，不足 6 位在前补 0
    println!("roses are #{:06x}", Color::Red as u32);
    println!("violets are #{:06x}", Color::Blue as u32);

    // === 3. 验证练习 2 的递增规则 ===
    println!("CustomNum::First = {}", CustomNum::First as i32);   // 输出 10
    println!("CustomNum::Second = {}", CustomNum::Second as i32); // 输出 11 (自动 +1)
    println!("CustomNum::Third = {}", CustomNum::Third as i32);   // 输出 30
    println!("CustomNum::Fourth = {}", CustomNum::Fourth as i32); // 输出 31 (自动 +1)

    // ==========================================
    // 💡 踩坑分析：为什么 Integer as Enum 是非法的？
    // ==========================================

    // //! TODO [踩坑练习 1]: 取消下一行注释并运行 `cargo check`
    // // let num = 0 as Number;
    //
    // 报错原因：Rust 编译器阻止无保护的原始转换。
    // 如果允许 `99 as Number`，而 Number 根本没有 99 对应的变体，
    // 这会导致未定义行为 (Undefined Behavior, UB)！
    // 小范围（明确状态）转大范围（整数）安全可行，
    // 大范围（任意整数）转小范围（有限状态）由于存在非法值风险，系统层面上不予直接开放
}