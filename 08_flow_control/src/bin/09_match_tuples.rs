// ch08_flow_control/src/bin/09_match_tuples.rs
//! 8.5.1 Destructuring Tuples (元组解构) 精读

fn main() {
    let triple = (0, -2, 3);

    println!("Tell me about {:?}", triple);

    // match 可以直接对元组进行结构匹配与变量绑定
    match triple {
        // 解构首元素为 0，并将第二、第三个元素分别绑定到 y 和 z
        (0, y, z) => println!("First is `0`, `y` is {:?}, and `z` is {:?}", y, z),

        // 匹配首元素为 1，使用 `..` 忽略后面的所有元素
        (1, ..) => println!("First is `1` and the rest doesn't matter"),

        // 匹配末尾元素为 2，忽略前面的元素
        (.., 2) => println!("Last is `2` and the rest doesn't matter"),

        // 匹配首元素为 3，末尾元素为 4
        (3, .., 4) => println!("First is `3`, last is `4`, and the rest doesn't matter"),

        // `_` 匹配并忽略所有元素
        _ => println!("It doesn't matter what they are"),
    }
}