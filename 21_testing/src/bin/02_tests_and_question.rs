// 【核心机制精读总结】
// 1. 测试函数签名扩展：`fn() -> Result<(), E>` 成为合法的测试端点。
// 2. `?` 操作符脱糖（Desugaring）：通过 `std::ops::Try` trait 进行控制流短路，隐式调用 `From::from` 进行错误类型转换。
// 3. `Termination` Trait 分发：Test Harness 依靠此机制将 `Err` 枚举变体隐式转换为测试失败信号。

// 被测函数：计算平方根，遇到负数时返回带有详细错误信息的 Result。
// 此处错误类型为 std::string::String，它实现了 Debug 从而可以被 Test Runner 打印。
pub fn sqrt(number: f64) -> Result<f64, String> {
    if number >= 0.0 {
        // Ok 变体包裹浮点数的幂运算结果
        Ok(number.powf(0.5))
    } else {
        // Err 变体在堆内存上分配一个 String 并返回
        Err("negative floats don't have square roots".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 【底层执行流程解密：Termination 分发器】
    // 此函数的签名被 rustc 测试属性宏识别后，Test Harness 内部的调度体（Dispatcher）
    // 会将该函数的返回值捕获并调用 `<Result<(), String> as Termination>::report(result)`。
    #[test]
    fn test_sqrt() -> Result<(), String> {
        let x = 4.0;
        
        // 【底层执行流程解密：? 操作符的控制流干预】
        // sqrt(x)? 会被编译器脱糖为类似如下模式匹配逻辑：
        // match sqrt(x) {
        //     Ok(val) => val,
        //     Err(err) => return Err(From::from(err)), // 将错误帧通过调用栈向上弹射
        // }
        // 若断言通过，则表达式继续执行。
        assert_eq!(sqrt(x)?.powf(2.0), x);
        
        // 测试成功通过的唯一合法标志是返回 unit type `()` 的 Ok 变体。
        Ok(())
    }
    
    // 附加演示：如果我们在此处引入一个会返回 Err 的测试（教材未直接给出但在设计理念中）
    // fn test_sqrt_negative() -> Result<(), String> {
    //     let _ = sqrt(-1.0)?; // 此处将提早返回 Err
    //     Ok(())
    // }
}

fn main() {
    println!("Please run `cargo test --bin 02_tests_and_question` to execute the tests.");
}