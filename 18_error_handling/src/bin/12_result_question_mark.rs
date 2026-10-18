// ==============================================================================
// 章节：18.4.4 Introducing ? & The try! macro (对应 PDF Page 24-25)
// 
// 【核心机制精读总结】：
// 1. ? 操作符的本质：
//    在 11_early_returns.rs 中，我们反复书写了模板代码：
//    `match expr { Ok(v) => v, Err(e) => return Err(From::from(e)) }`
//    Rust 引入后缀操作符 `?` 作为该模板的终极语法糖。
// 
// 2. 历史沿革：
//    - 在早期 Rust (1.13 之前)，官方使用标准库宏 `try!(expr)`；
//    - `try!` 是前缀调用宏，多层调用如 `try!(try!(foo()).bar())`，极具破坏性；
//    - Rust 1.13 引入了后缀的 `?` 操作符：`foo()?.bar()?`，既保持了过程式的阅读体验，
//      又消除了所有样板代码。
//    - 注意：在现代 Rust (Edition 2018/2021) 中，`try!` 宏已被完全弃用，一律使用 `?`。
// 
// 3. ? 的两层功能：
//    - 成功时解包出内部值并交付外部表达式；
//    - 失败时提前返回 Err(...)，并且隐式调用了 `From::from` 进行错误类型转换！
// ==============================================================================

use std::num::ParseIntError;

/// 范式 1：现代 Rust 标准写法 —— 使用后缀 ? 操作符
fn multiply_modern(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
    // ? 的语义：
    // 若 parse 返回 Ok(n)，则把 n 赋给变量；
    // 若 parse 返回 Err(e)，则当前 multiply_modern 函数立即停止执行并返回 Err(e)！
    let first_number = first_number_str.parse::<i32>()?;
    let second_number = second_number_str.parse::<i32>()?;

    Ok(first_number * second_number)
}

/// 范式 2：Rust 历史考古 —— 使用 try! 宏 (对应 PDF Page 24-25)
/// 为了避免现代编译器对废弃 try! 产生告警，我们显式添加 allow(deprecated)
#[allow(deprecated)]
fn multiply_legacy(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
    // try! 宏的展开结果与 ? 完全等价，但由于是前缀宏包装，视觉可读性较差
    let first_number = r#try!(first_number_str.parse::<i32>());
    let second_number = r#try!(second_number_str.parse::<i32>());

    Ok(first_number * second_number)
}

fn print_info(result: Result<i32, ParseIntError>) {
    match result {
        Ok(n) => println!("  -> [计算成功]: {}", n),
        Err(e) => println!("  -> [提前退出]: {}", e),
    }
}

fn main() {
    println!("=== 1. 测试现代 ? 操作符 ===");
    print_info(multiply_modern("10", "2"));
    print_info(multiply_modern("t", "2"));

    println!("\n=== 2. 测试旧版 try! 宏（验证历史等价性） ===");
    print_info(multiply_legacy("10", "2"));
    print_info(multiply_legacy("t", "2"));

    println!("\n=== 12_result_question_mark 运行完毕 ===");
}