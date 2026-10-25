// 【核心机制精读总结】
// 1. #[should_panic] 属性：反转测试结果状态机（Panic = Pass, Return = Fail）。
// 2. catch_unwind 边界：利用运行时机制拦截由 panic! 宏引发的控制流栈展开（Unwinding）。
// 3. 载荷（Payload）子串匹配：通过 expected 参数实现针对恐慌内存载荷的精确向下转型和模式匹配。

// 业务函数：由于业务逻辑特殊限制，不能产生结果为 0 的除法，并拒绝除以 0。
// 任何违背上述前置条件（Pre-conditions）的调用都将导致线程恐慌。
pub fn divide_non_zero_result(a: u32, b: u32) -> u32 {
    if b == 0 {
        // 分支 1：除数为 0。此处的字符串字面量将作为 Panic Payload 被投递到运行时堆栈。
        panic!("Divide-by-zero error");
    } else if a < b {
        // 分支 2：由于使用了整型除法，若 a < b 则结果必为 0，触犯业务契约。
        panic!("Divide result is zero");
    }
    a / b
}

#[cfg(test)]
mod tests {
    use super::*;

    // 基础对照组：验证合规路径。不会触发 Panic。
    #[test]
    fn test_divide() {
        assert_eq!(divide_non_zero_result(10, 2), 5);
    }

    // 【底层执行流程解密：泛化拦截】
    // Test Harness 内部执行类似于:
    // match std::panic::catch_unwind(|| test_any_panic()) {
    //     Ok(_) => test_failed("test did not panic as expected"),
    //     Err(_) => test_passed(), // 只要有任何 Panic Payload 抛出即判定成功
    // }
    #[test]
    #[should_panic]
    fn test_any_panic() {
        divide_non_zero_result(1, 0); // 将触发 "Divide-by-zero error"
    }

    // 【底层执行流程解密：精确匹配与向下转型】
    // Test Harness 内部执行类似于:
    // match std::panic::catch_unwind(|| test_specific_panic()) {
    //     Ok(_) => test_failed("test did not panic"),
    //     Err(payload) => {
    //         let msg = payload.downcast_ref::<&str>().or_else(|| payload.downcast_ref::<String>());
    //         if msg.unwrap().contains("Divide result is zero") { test_passed() } else { test_failed() }
    //     }
    // }
    #[test]
    #[should_panic(expected = "Divide result is zero")]
    fn test_specific_panic() {
        divide_non_zero_result(1, 10); // 将精确触发 "Divide result is zero"
    }

    // `expected = ""` 的等效简写语法，是编译器的语法糖（Syntactic Sugar）。
    // 在 AST 展开阶段，它会被统一规范化为 #[should_panic(expected = "...")] 形式。
    #[test]
    #[should_panic = "Divide result is zero"] // This also works
    fn test_specific_panic_shorthand() {
        divide_non_zero_result(1, 10);
    }
}

fn main() {
    println!("Please run `cargo test --bin 03_testing_panics` to execute the tests.");
}