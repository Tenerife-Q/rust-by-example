// ch08_flow_control/src/bin/02_loop.rs
//! 8.2 loop 基础精读
//! 
//! 重点解析：
//! 1. loop 表示无限循环，直到显式调用 break。
//! 2. continue 会跳过当前迭代的剩余代码，直接进入下一次循环。

fn main() {
    let mut count = 0u32;

    println!("Let's count until infinity!");

    // 无限循环开始
    loop {
        count += 1;

        if count == 3 {
            println!("three");
            // 跳过本次循环剩余部分，直接进入下一次迭代
            continue;
        }

        println!("{}", count);

        if count == 5 {
            println!("OK, that's enough"); 
            // 终止并退出当前 loop
            break;  
        }
    }
}