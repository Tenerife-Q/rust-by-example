// ch08_flow_control/src/bin/04_loop_returning.rs
//! 8.2.2 Returning from loops (从循环中返回值) 精读
//! 
//! 重点解析：
//! 1. loop 表达式的值由 `break expression;` 决定。
//! 2. 只有 loop 支持 break 带返回值，while 和 for 都不支持（其表达式求值永远为 ()）。

fn main() {
    let mut counter = 0;

    // loop 表达式求值，并将结果绑定到 result 变量
    let result = loop { 
        counter += 1;

        if counter == 10 {
            // 退出 loop 并将 counter * 2 作为整个 loop 表达式的返回值
            break counter * 2;
        }
    }; // 注意：let 赋值语句结尾需要分号

    assert_eq!(result, 20);
    println!("Loop returned result: {}", result);

    // ----------------------------------------------------
    // 【动手实验 2】：模拟带计数的网络重试逻辑
    // 补全 todo!()：当 retry_count 达到 3 时，返回 "Success"，否则持续递增。
    // ----------------------------------------------------
    let mut retry_count = 0;
    let status: &'static str = loop {
        // &' static str 表示一个具有静态生命周期的字符串切片引用
        // 'static 静态生命周期标识
        // & str 表示字符串切片引用
        // 这里不显式指定类型也可以，Rust 会根据 break 的返回值推断出类型
        retry_count += 1;
        if retry_count == 3 {
            break "Success";
        }
    };

    println!("Status: {}, Total retries: {}", status, retry_count);
}