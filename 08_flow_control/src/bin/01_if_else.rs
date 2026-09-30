// ch08_flow_control/src/bin/01_if_else.rs
//! 8.1 if/else 分支控制精读
//! 
//! 重点解析：
//! 1. if/else 条件句不需要括号 ()，但执行代码块必须用花括号 {} 包裹。
//! 2. if/else 是表达式，可直接用于 let 赋值。
//! 3. 强类型要求：所有分支返回的类型必须完全一致！

fn main() {
    let n = 5;

    // 1. 基础条件分支：逻辑判断不加小括号 ()
    if n < 0 {
        print!("{} is negative", n); 
    } else if n > 0 {
        print!("{} is positive", n); 
    } else {
        print!("{} is zero", n); 
    }

    // 2. if/else 表达式与类型推导
    // 整个 if/else 块求值得到一个 i32，并绑定给 big_n
    let big_n = if n < 10 && n > -10 {
        println!(", and is a small number, increase ten-fold"); 
        // 注意：此处没有分号，表示返回该表达式的值 (i32)
        10 * n 
    } else {
        println!(", and is a big number, halve the number"); 
        // 匹配类型：必须同为 i32
        n / 2

        // ----------------------------------------------------
        // 【动手实验 1】：如果n/2; 加上分号 ;，会发生什么？请尝试编译并观察报错信息。
        // 表达式转化为语句 整个else分支代码块{}的求值结果就会变成()，与if分支的i32类型不匹配，编译器会报错
        // if/else里面返回类型必须一致，编译器会报错
        // ----------------------------------------------------
    }; // 注意：let 语句结尾必须有分号 ; 
    // 是因为 let 是语句 (Statement)，而 if/else 是表达式 (Expression)
    // 最后有;是因为 let 语句本身不返回值，整个 if/else 表达式的求值结果被绑定给 big_n

    println!("{} -> {}", n, big_n); 

    // ----------------------------------------------------
    // 【动手实验 2】：验证控制流与表达式求值
    // 请完成下面的 todo!()，使得 is_even 为 bool 类型，判断 n 是否为偶数
    // ----------------------------------------------------
    let is_even: bool = if n % 2 == 0 {
        true
    } else {
        false
    };

    println!("Is {} even? {}", n, is_even);
}