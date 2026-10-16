// ============================================================================
// 《Rust by Example》第 17.2 节：语法与指示符（Syntax / Designators）
// 文件位置: ch17_macros/src/bin/designators.rs
// 运行命令: cargo run -p ch17_macros --bin designators
// ============================================================================

/// 该宏使用 `ident` 指示符接收一个标识符，
/// 并动态在编译期生成对应名称的函数。
macro_rules! create_function {
    // `$func_name:ident` 匹配函数或变量名标识符
    ($func_name:ident) => {
        fn $func_name() {
            // `stringify!` 将标识符转换为字符串字面量
            println!("You called {:?}()", stringify!($func_name));
        }
    };
}

// 利用宏创建名为 `foo` 和 `bar` 的两个函数
create_function!(foo);
create_function!(bar);

/// 该宏使用 `expr` 指示符接收一个任意表达式，
/// 并将其源码文本和计算结果同时打印出来。
macro_rules! print_result {
    ($expression:expr) => {
        // stringify! 将表达式原样转为字符串，而 $expression 执行该表达式
        println!("{:?} = {:?}", stringify!($expression),$expression);
    };
}

fn main() {
    // 调用由宏生成的函数
    foo();
    bar();

    // 传递简单的算术表达式
    print_result!(1u32 + 1);

    // 在 Rust 中，代码块（Block）本身也是表达式！
    // 这里展示了向 `expr` 指示符传递多行代码块的强大能力。
    print_result!({
        let x = 1u32;
        x * x + 2 * x - 1
    });
}