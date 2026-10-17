// ==============================================================================
// 章节：18.4.1 map for Result (对应 PDF Page 20-21)
// 
// 【核心机制精读总结】：
// 1. Result::map 与 Result::and_then 的语义：
//    - result.map(|val| ...):
//      若为 Ok(val)，执行闭包并将计算产物重新包裹在 Ok 中返回；若为 Err(e)，透传错误。
//    - result.and_then(|val| ...):
//      若闭包自身返回一个新的 Result（即第二个操作可能失败），使用 and_then
//      防止出现 Result<Result<T, E>, E> 的双重嵌套。
// 
// 2. 管道流水线重构过程：
//    - 原始写法：嵌套 match（代码两层缩进，Err 重复转发）；
//    - 组合子写法：
//      first.parse().and_then(|n1| second.parse().map(|n2| n1 * n2))
//      第一步成功后进入 and_then 闭包，第二步成功后在 map 闭包内做乘法并自动封装为 Ok。
// ==============================================================================

use std::num::ParseIntError;

/// 方案 A：使用纯 match 模式匹配（PDF Page 20 官方原型，繁琐且臃肿）
fn multiply_with_match(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
    match first_number_str.parse::<i32>() {
        Ok(first_number) => {
            match second_number_str.parse::<i32>() {
                Ok(second_number) => Ok(first_number * second_number),
                Err(e) => Err(e), // 重复转发第二步的解析错误
            }
        }
        Err(e) => Err(e), // 重复转发第一步的解析错误
    }
}

/// 方案 B：使用函数式组合子 and_then 与 map（PDF Page 21 官方推荐）
fn multiply_with_combinators(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
    // 语义：
    // 1. 解析第一个数字；
    // 2. 若成功，and_then 执行后续闭包（该闭包内部返回新的 Result）；
    // 3. 在闭包中解析第二个数字，并通过 map 将两数相乘重新封入 Ok 中返回；
    // 4. 任意环节失败，错误自动穿透至最外层直接返回。
    first_number_str.parse::<i32>().and_then(|first_number| {
        second_number_str
            .parse::<i32>()
            .map(|second_number| first_number * second_number)
    })
}

/// 打印统一结果的辅助函数
fn print_result(result: Result<i32, ParseIntError>) {
    match result {
        Ok(n) => println!("  -> [成功] 乘法结果为: {}", n),
        Err(e) => println!("  -> [捕获错误] 无法完成计算，原因: {}", e),
    }
}

fn main() {
    println!("=== 1. 验证两种实现逻辑一致性 (正常用例: 10 * 2) ===");
    let res_match = multiply_with_match("10", "2");
    let res_comb = multiply_with_combinators("10", "2");
    assert_eq!(res_match, res_comb);
    print_result(res_comb);

    println!("\n=== 2. 验证错误捕获 (非法字符输入: 't' * 2) ===");
    let err_match = multiply_with_match("t", "2");
    let err_comb = multiply_with_combinators("t", "2");
    assert_eq!(err_match, err_comb);
    print_result(err_comb);

    println!("\n=== 3. 验证第二个参数错误 (10 * 'abc') ===");
    let err_second = multiply_with_combinators("10", "abc");
    print_result(err_second);

    println!("\n=== 09_result_map 运行完毕 ===");
}