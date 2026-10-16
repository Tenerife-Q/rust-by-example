// ============================================================================
// 《Rust by Example》第 17.6 节：DSL (领域特定语言)
// 文件位置: ch17_macros/src/bin/06_dsl.rs
// 运行命令: cargo run -p ch17_macros --bin 06_dsl
// ============================================================================

/// 定义一个名为 `calculate` 的宏，用来实现一个简单的嵌入式计算器 DSL。
macro_rules! calculate {
    // 匹配 `eval` 关键字后跟一个表达式的模式
    (eval $e:expr) => {
        {
            // 强制将计算结果类型约束为无符号整数 usize
            let val: usize = $e;
            // 将表达式原样转为字符串，并输出计算结果
            println!("{} = {}", stringify!($e), val);
        }
    };
}

fn main() {
    // 注意：`eval` 并不是 Rust 的关键字！
    // 但通过宏，我们可以创造出这种类似微型脚本语言的直观语法。
    calculate! {
        eval 1 + 2
    }

    calculate! {
        eval (1 + 2) * (3 / 4)
    }
}