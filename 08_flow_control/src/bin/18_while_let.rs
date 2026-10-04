// ch08_flow_control/src/bin/18_while_let.rs
//! 8.8 while let 精读

fn main() {
    let mut optional = Some(0);

    // 只要 optional 依然能匹配到 Some(i)，循环就继续
    while let Some(i) = optional {
        if i > 9 {
            println!("Greater than 9, quit!");
            // 将 optional 置为 None，下次循环条件判定失败，退出循环
            optional = None;
        } else {
            println!("`i` is `{:?}`. Try again.", i);
            optional = Some(i + 1);
        }
    }

    // ----------------------------------------------------
    // 【常见应用】：逐步消费 Stack / Vector
    // ----------------------------------------------------
    let mut stack = vec![1, 2, 3];

    // pop() 返回 Option<T>，当 stack 被抽空时 pop() 返回 None，循环自动终止
    while let Some(top) = stack.pop() {
        println!("Popped: {}", top);
    }
}