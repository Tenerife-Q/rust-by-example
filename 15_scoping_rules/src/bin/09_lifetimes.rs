// src/bin/09_lifetimes.rs

// 对应 RBE 15.9 节：生命周期与作用域的对比
// 生命周期的边界通过注释进行直观标记

fn main() {
    let i = 3; // 变量 i 的生命周期开始

    { // 嵌套作用域 1 开始
        // `borrow1` 的生命周期自此开始
        let borrow1 = &i; 
        
        // 作用域和生命周期的区别：
        // 这里的 print 语句是 borrow1 的最后一次使用 (Last Use)
        println!("borrow1: {}", borrow1); 
    } // `borrow1` 的生命周期在此处结束，即使外层大括号还未到底

    { // 嵌套作用域 2 开始
        // `borrow2` 的生命周期自此开始
        let borrow2 = &i; 
        
        println!("borrow2: {}", borrow2); 
    } // `borrow2` 的生命周期在此处结束

    println!("Variable i (value: {}) is still valid and accessible.", i);
} // 变量 i 的生命周期在此处正式结束