// ch08_flow_control/src/bin/15_match_binding.rs
//! 8.5.7 Binding (@ 绑定) 精读

fn age() -> u32 {
    15
}

fn some_number() -> Option<u32> {
    Some(42)
}
// 当你需要匹配一个范围（如 n @ 13..=19）或特定模式（如 Some(n @ 42)），
// 又想在分支体中使用这个值本身时，
// @ 符号可以在匹配成功的瞬间将原始值绑定到指定的变量名上。
fn main() {
    println!("Tell me what type of person you are:");

    // 1. 在范围匹配的同时，使用 variable @ range 将匹配到的值绑定到变量名
    match age() {
        0 => println!("I haven't celebrated my first birthday yet"),
        
        // n 被绑定为 1..=12 范围内的实际数字
        n @ 1..=12 => println!("I'm a child of age {:?}", n),
        
        // n 被绑定为 13..=19 范围内的数值
        n @ 13..=19 => println!("I'm a teen of age {:?}", n),
        
        _ => println!("I'm an adult"),
    }

    // 2. 解构枚举变体时使用 @ 绑定特定条件
    match some_number() {
        // Got Some variant, 同时要求内部的值为 42，并将该值绑定给变量 n
        Some(n @ 42) => println!("The Answer: {}!", n),
        
        // 匹配其他数字
        Some(n) => println!("Not interesting... {}", n),
        
        None => (),
    }
}