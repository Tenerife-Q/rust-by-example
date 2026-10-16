// ============================================================================
// 《Rust by Example》第 17.1 节：Macros 基础 / macro_rules!
// 文件位置: ch17_macros/src/bin/macro_rules.rs
// 运行命令: cargo run -p ch17_macros --bin macro_rules
// ============================================================================

/// 定义一个名为 `say_hello` 的简单声明式宏（Declarative Macro）。
/// `macro_rules!` 是用来创建宏的宏。
macro_rules! say_hello {
    // `()` 表示该宏匹配时不接受任何参数（空模式）。
    () => {
        // 宏体：当匹配成功时，宏将被替换为以下源代码。
        println!("Hello, Rust Macros!");
    };
}

fn main() {
    // 调用宏。注意结尾的叹号 `!` 表明这是一个宏调用而非普通函数。
    // 在编译预处理阶段，该行将被展开为：println!("Hello, Rust Macros!");
    say_hello!();
}