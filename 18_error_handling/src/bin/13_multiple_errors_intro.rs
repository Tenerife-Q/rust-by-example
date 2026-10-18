// ==============================================================================
// 章节：18.5 Multiple error types (对应 PDF Page 26)
// 
// 【核心机制精读总结】：
// 1. 痛点场景展现：
//    在 double_first 函数中，我们需要完成两件事：
//    - 步骤 1: 取出切片的第一个元素 -> vec.first() 返回 Option<&str>
//    - 步骤 2: 将该元素解析为数字并翻倍 -> first.parse::<i32>() 返回 Result<i32, ParseIntError>
// 
// 2. 隐式崩溃的危害：
//    若使用 unwrap()：
//    - 面对空切片（[]），步骤 1 触发 panic（Option unwrap 崩溃）；
//    - 面对非法字符串（"tofu"），步骤 2 触发 panic（Result unwrap 崩溃）。
//    两种完全不同的错误被暴力掩盖在 panic 之后，调用者无法在编译期做任何容错预案。
// ==============================================================================

/// 反面教材：暴力使用 unwrap() 处理混合错误（PDF Page 26 官方原型）
fn double_first_risky(vec: Vec<&str>) -> i32 {
    let first = vec.first().unwrap(); // 隐患 1：若 vector 为空，在此处发生 panic
    2 * first.parse::<i32>().unwrap() // 隐患 2：若元素无法解析为整数，在此处发生 panic
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 正常路径测试 ===");
    println!("首元素翻倍结果: {}", double_first_risky(numbers)); // 42 * 2 = 84

    println!("\n=== 2. 观测错误 1：传入空容器触发 panic ===");
    let handle_empty = std::thread::spawn(move || {
        double_first_risky(empty);
    });
    if let Err(e) = handle_empty.join() {
        println!("  [捕获崩溃 1] 空切片导致 vec.first().unwrap() 爆开！");
        if let Some(msg) = e.downcast_ref::<&str>() {
            println!("  [详情]: {}", msg);
        }
    }

    println!("\n=== 3. 观测错误 2：传入非法格式文本触发 panic ===");
    let handle_strings = std::thread::spawn(move || {
        double_first_risky(strings);
    });
    if let Err(e) = handle_strings.join() {
        println!("  [捕获崩溃 2] 非数字字符串导致 parse::<i32>().unwrap() 爆开！");
        if let Some(msg) = e.downcast_ref::<&str>() {
            println!("  [详情]: {}", msg);
        }
    }

    println!("\n=== 13_multiple_errors_intro 演示完毕，接下来探索优雅解法 ===");
}