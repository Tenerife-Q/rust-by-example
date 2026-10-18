// ==============================================================================
// 章节：18.4.3 Early returns (对应 PDF Page 23)
// 
// 【核心机制精读总结】：
// 1. 函数式 vs 过程式提前返回：
//    组合子（map/and_then）在链路较短时非常漂亮；但若业务需要穿插复杂的日志打点、
//    多变量交叉校验时，闭包链条就会显得割裂。
//    此时，“提前返回（Early Return / Guard Clause）”成为最清晰直观的替代方案。
// 
// 2. 提前返回模式结构：
//    let val = match expr {
//        Ok(v) => v,
//        Err(e) => return Err(e), // 关键：提前 return，打断当前函数流
//    };
//    通过这种守卫写法，成功值直接在当前栈帧解包出来，后续代码保持完全平铺直叙。
// ==============================================================================

use std::num::ParseIntError;

/// 使用 match + return Err(e) 实现平铺的卫语句流
fn multiply_early_return(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
    // 守卫 1：解析第一个参数，若失败立即中断退出
    let first_number = match first_number_str.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };

    // 守卫 2：解析第二个参数，若失败立即中断退出
    let second_number = match second_number_str.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };

    // 两个步骤均未发生提前返回，此处代码平铺，直接进行业务计算
    Ok(first_number * second_number)
}

fn print_status(result: Result<i32, ParseIntError>) {
    match result {
        Ok(n) => println!("  -> [提前返回模式] 计算成功: {}", n),
        Err(e) => println!("  -> [提前返回模式] 提前短路返回错误: {}", e),
    }
}

fn main() {
    println!("=== 1. 测试提前返回守卫逻辑 ===");
    print_status(multiply_early_return("10", "2"));
    print_status(multiply_early_return("t", "2"));
    print_status(multiply_early_return("10", "bad_int"));

    println!("\n=== 11_early_returns 运行完毕 ===");
}