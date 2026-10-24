// ==============================================================================
// 【核心机制精读总结】
// 1. 获取参数迭代器：`std::env::args()` 提供了一个产生 `String` 的迭代器。
// 2. 注意点：由于操作系统可能传入无效的 UTF-8 字符序列，如果发生这种情况，`args()` 会直接 Panic。
//    如果我们要写系统级稳健工具，应使用 `std::env::args_os()` 接收原生的 `OsString`。
// 3. 收集机制（collect）：这是一个极其强大的泛型方法。它不知道你想把迭代器变成什么结构，
//    你需要显式指定（或由上下文推导）类型，比如 `Vec<String>`。
// ==============================================================================

use std::env;

fn main() {
    // 【类型系统与迭代器消费】：
    // args() 是一个惰性迭代器。`.collect()` 会一直调用 .next()，
    // 直到耗尽系统参数，并将它们装入一个堆分配的动态数组 `Vec` 中。
    let args: Vec<String> = env::args().collect();

    // 按照 C 语言的传统（如 argc/argv），第 0 个参数永远是用来启动本程序的“可执行文件路径”。
    println!("My path is {}.", args[0]);

    // 【切片安全引用】：
    // `&args[1..]` 获取除了程序名之外的所有真实传入的参数的只读切片。
    // 如果没有传参数，`args.len()` 为 1，`1..` 切片为空，不会发生越界 Panic！
    println!("I got {:?} arguments: {:?}.", args.len() - 1, &args[1..]);
}

// # 在 cargo run 后面加上 `--`，其后的内容都会作为参数传递给你的程序，而不是传递给 cargo！
// cargo run -p ch20_std_misc --bin 12_program_arguments -- hello rust 42
// 输出：My path is /path/to/your/executable.
// I got 3 arguments: ["hello", "rust", "42"].