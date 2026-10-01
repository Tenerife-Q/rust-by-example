// ch08_flow_control/src/bin/06_for_range.rs
//! 8.4 for and range 精读
//! 
//! 重点解析：
//! 1. 1..101 表示 1 到 100（左闭右开）。
//! 2. 1..=100 表示 1 到 100（双闭区间）。
//! 3. .rev() 用于反向计数。

fn main() {
    // 1. 左闭右开区间 a..b
    for n in 1..101 { //
        if n % 15 == 0 {
            println!("fizzbuzz");
        } else if n % 3 == 0 {
            println!("fizz");
        } else if n % 5 == 0 {
            println!("buzz");
        } else {
            println!("{}", n);
        }
    }

    // 2. 双闭区间 a..=b
    for n in 1..=100 { 
        if n % 15 == 0 {
            println!("fizzbuzz");
        }
    }

    // 3. 反向迭代 .rev()
    println!("倒计时开始：");
    for i in (1..=5).rev() { 
        println!("{}", i);
    }
    println!("发射！");
}