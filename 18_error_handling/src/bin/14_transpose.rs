// ==============================================================================
// 章节：18.5.1 Pulling Results out of Options & transpose (对应 PDF Page 27)
// 
// 【核心机制精读总结】：
// 1. 嵌套方案 (Option<Result<T, E>>):
//    外层保留 Option 表达是否有元素，内层保留 Result 表达解析是否成功。
//    调用方需要写双层模式匹配，极为繁琐。
// 
// 2. transpose 转置方法 (类型矩阵互换)：
//    标准库提供了 Option::transpose 与 Result::transpose。
//    它将 `Option<Result<T, E>>` 瞬间逆转为 `Result<Option<T>, E>`！
//    - Some(Ok(v))  -> Ok(Some(v))  (解析成功有值)
//    - None         -> Ok(None)      (空切片属于合法的无值状态，无错误)
//    - Some(Err(e)) -> Err(e)        (非法格式直接提升为顶层致命错误，便于 ? 短路)
// ==============================================================================

use std::num::ParseIntError;

/// 方案 1：原初嵌套写法（外层 Option，内层 Result）
fn double_first_nested(vec: Vec<&str>) -> Option<Result<i32, ParseIntError>> {
    // 外层 Option::map：如果有元素，对其进行解析
    // 内层 Result::map：如果解析成功，计算翻倍
    vec.first().map(|first| {
        first.parse::<i32>().map(|n| 2 * n)
    })
}

/// 方案 2：利用 transpose 转置（外层提拔为 Result，内层收敛为 Option）
fn double_first_transposed(vec: Vec<&str>) -> Result<Option<i32>, ParseIntError> {
    let opt = vec.first().map(|first| {
        first.parse::<i32>().map(|n| 2 * n)
    });

    // 核心转换：将 Option<Result<i32, ParseIntError>>
    // 转置为 Result<Option<i32>, ParseIntError>
    opt.transpose()
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 观测方案 1：嵌套 Option<Result<T, E>> 的表现 ===");
    println!("正常数据: {:?}", double_first_nested(numbers.clone())); // Some(Ok(84))
    println!("空容器:   {:?}", double_first_nested(empty.clone()));   // None
    println!("坏格式:   {:?}", double_first_nested(strings.clone())); // Some(Err(...))

    println!("\n=== 2. 观测方案 2：转置后 Result<Option<T>, E> 的优雅表现 ===");
    // 注意看类型的反转：
    // 成功且有值 -> Ok(Some(84))
    // 成功但无值 -> Ok(None)
    // 发生解析错误 -> 错误直接被“抽”到了顶层 Err(...)，可以用 ? 统一向上汇报！
    println!("正常数据 (转置后): {:?}", double_first_transposed(numbers));
    println!("空容器   (转置后): {:?}", double_first_transposed(empty));
    println!("坏格式   (转置后): {:?}", double_first_transposed(strings));

    println!("\n=== 14_transpose 验证完成 ===");
}