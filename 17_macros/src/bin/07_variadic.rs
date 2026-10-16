// ============================================================================
// 《Rust by Example》第 17.7 节：可变参数接口（Variadic Interfaces）
// 文件位置: ch17_macros/src/bin/07_variadic.rs
// 运行命令: cargo run -p ch17_macros --bin 07_variadic
// ============================================================================

/// 扩展 `calculate!` 宏，使其支持接受任意数量的 `eval` 表达式。
macro_rules! calculate {
    // 1. 单个 `eval` 的基础匹配模式
    (eval $e:expr) => {
        {
            let val: usize = $e; // 强制类型为无符号整数
            println!("{} = {}", stringify!($e), val);
        }
    };

    // 2. 多个 `eval` 的递归分解模式
    // 匹配第一个 `eval $e`，后面通过 `$(eval $es),+` 匹配一个或多个后续的 `eval` 表达式。
    (eval $e:expr, $(eval$es:expr),+) => {
        {
            // 先计算并打印当前的表达式
            calculate! { eval $e }
            // 递归调用宏自身，处理剩下的表达式列表
            calculate! { $(eval$es),+ }
        }
    };
}

fn main() {
    // 惊艳时刻：像 `println!` 一样，一次性传入多个可变参数进行批量计算！
    calculate! {
        eval 1 + 2,
        eval 3 + 4,
        eval (2 * 3) + 1
    }
}