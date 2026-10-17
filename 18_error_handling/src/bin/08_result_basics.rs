// ==============================================================================
// 章节：18.4 Result & Using Result in main (对应 PDF Page 18-19)
// 
// 【核心机制精读总结】：
// 1. Result<T, E> 的设计哲学：
//    pub enum Result<T, E> {
//        Ok(T),
//        Err(E),
//    }
//    与仅表示“存在/缺失”的 Option 不同，Result 强制携带了错误原因 E。
//    任何返回 Result 的标准库方法（如 parse、File::open）都在类型上警告你：
//    “该操作极可能因外部世界（IO、非法输入）的不确定性而失败，必须显式应对”。
// 
// 2. main 函数的 Termination 特征：
//    传统 main 函数返回 ()，遇到错误只能靠 panic 强退。
//    modern Rust 允许 `fn main() -> Result<(), E>`：
//    - 成功时返回 Ok(())，操作系统退出码为 0；
//    - 失败时提前返回 Err(e)，运行时会自动调用 Debug 格式打印错误，并向 OS 返回非零退出码。
// ==============================================================================

use std::num::ParseIntError;

/// 危险示例：使用 unwrap() 解析两个字符串并计算乘积
/// 若输入字符串无法被解析为合法 i32（例如包含字母或溢出），unwrap 会直接引发不可恢复的 panic!
fn multiply_risky(first_number_str: &str, second_number_str: &str) -> i32 {
    let first_number = first_number_str.parse::<i32>().unwrap();// parse::<i32>将字符串解析为 i32，若失败则返回 Err(e)，unwrap() 会触发 panic!
    let second_number = second_number_str.parse::<i32>().unwrap();
    first_number * second_number
}

/// 演示 main 函数返回 Result<(), ParseIntError> (PDF Page 19 规范)
fn main() -> Result<(), ParseIntError> {
    println!("=== 1. 测试基础 unwrap 成功场景 ===");
    let twenty = multiply_risky("10", "2");
    println!("乘法计算结果: double is {}", twenty);

    println!("\n=== 2. 观察 parse 解析失败时的 panic 现场 ===");
    // 在子线程运行，捕获由 unwrap 造成的 panic 崩溃
    let thread_handle = std::thread::spawn(|| {
        multiply_risky("t", "2");
    });

    if let Err(panic_info) = thread_handle.join() {
        println!("  [主线程捕获] 成功截获了 multiply_risky 触发的 panic！");
        if let Some(msg) = panic_info.downcast_ref::<String>() {
            println!("  [崩溃信息]: {}", msg);
        }
    }

    println!("\n=== 3. 验证 main 函数直接返回 Result 的处理机制 ===");
    let valid_str = "10";
    // 手动使用 match 校验字符串解析
    let number = match valid_str.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e), // 若解析失败，提前以 Err 形式退出 main
    };

    println!("在 main 中安全解析得到数字: {}", number);

    // 工业规范：main 结尾显式返回 Ok(())
    Ok(())
}