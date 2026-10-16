// ============================================================================
// 《Rust by Example》第 17.3 节：Overload（重载）
// 文件位置: ch17_macros/src/bin/03_overload.rs
// 运行命令: cargo run -p ch17_macros --bin 03_overload
// ============================================================================

/// 定义一个名为 `test` 的宏，展示如何通过多分支实现参数与语法的重载。
/// 每一个匹配分支都通过分号 `;` 隔开。
macro_rules! test {
    // 分支一：匹配 `$left:expr, and $right:expr` 形式的参数组合
    // 注意：根据 Rust 宏的 Follow-set 限制，$expr 后面不能直接跟普通标识符，
    // 这里使用逗号 `,` 将表达式与自定义的 `and` 关键字隔开，确保解析无歧义。
    ($left:expr, and $right:expr) => {
        println!(
            "{:?} and {:?} is {:?}",
            stringify!($left),
            stringify!($right),
            $left && $right
        );
    };

    // 分支二：匹配 `$left:expr; or $right:expr` 形式的参数组合
    // 这里 `$left:expr` 后面紧跟分号 `;`，由于分号属于合法的 Follow-set 标记，
    // 因此不需要额外的逗号。
    ($left:expr; or $right:expr) => {
        println!(
            "{:?} or {:?} is {:?}",
            stringify!($left),
            stringify!($right),
            $left || $right
        );
    };
}

fn main() {
    // 调用第一个匹配分支（使用逗号和 `and` 模板）
    test!(1i32 == 1i32, and 2i32 == 4i32);

    // 调用第二个匹配分支（使用分号和 `or` 模板）
    test!(true; or false);
}