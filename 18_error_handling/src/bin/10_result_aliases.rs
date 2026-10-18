// ==============================================================================
// 章节：18.4.2 aliases for Result (对应 PDF Page 22)
// 
// 【核心机制精读总结】：
// 1. 为什么需要 Result 别名？
//    在一个特定功能模块（如解析模块、加密模块、网络请求模块）中，
//    绝大多数函数产出的 Err 类型都是固定的（例如 ParseIntError 或 自定义模块错误）。
//    重复书写 `Result<T, CustomError>` 造成严重的视觉噪声。
// 
// 2. 类型别名 (Type Alias) 语法：
//    type AliasedResult<T> = Result<T, SpecificError>;
//    把固定的 Err 类型硬编码进别名内部，使得函数签名只需关注成功类型 T。
// 
// 3. 标准库的先驱典范：
//    std::io 模块内置了泛型别名：
//    pub type Result<T> = std::result::Result<T, std::io::Error>;
//    因此标准库中所有的读写函数（如 `File::open` 返回 `io::Result<File>`）签名都极其简洁。
// ==============================================================================

use std::num::ParseIntError;

// 定义专属于本模块的泛型 Result 别名，固定错误类型为 ParseIntError
type AliasedResult<T> = Result<T, ParseIntError>;

/// 使用别名后，函数签名由：
/// `fn multiply(...) -> Result<i32, ParseIntError>`
/// 大幅精简为：
/// `fn multiply(...) -> AliasedResult<i32>`
fn multiply(first_number_str: &str, second_number_str: &str) -> AliasedResult<i32> {
    first_number_str.parse::<i32>().and_then(|first_number| {
        second_number_str
            .parse::<i32>()
            .map(|second_number| first_number * second_number)
    })
}

/// 打印函数同样享受别名带来的简洁签名
fn print(result: AliasedResult<i32>) {
    match result {
        Ok(n) => println!("  -> 计算成功，n 是: {}", n),
        Err(e) => println!("  -> 捕获错误，原因: {}", e),
    }
}

fn main() {
    println!("=== 1. 使用 AliasedResult 别名运行测试 ===");
    print(multiply("10", "2"));
    print(multiply("t", "2"));
    print(multiply("100", "foo"));

    println!("\n=== 10_result_aliases 运行完毕 ===");
}