// ch08_flow_control/src/bin/07_for_iterators.rs
//! 8.4.1 for and iterators 精读（高频核心！）
//! 
//! 重点解析：
//! 1. iter(): 借用 (&T)，集合可复用。
//! 2. into_iter(): 转移所有权 (T)，集合被消耗，后续不可用。
//! 3. iter_mut(): 可变借用 (&mut T)，可修改内部数据。
//  这里关于match元素的pointers没理解的可以看本章之后的文件 就是& *这些match的解构

fn main() {
    // ----------------------------------------------------
    // 1. iter()：只读借用 
    // 产生元素类型：&T（元素的引用）
    // 集合保留所有权，只被借用。循环后集合仍可继续使用。   
    // 只读遍历：打印、条件过滤、查找、计算总和等。
    // ----------------------------------------------------
    let names = vec!["Bob", "Frank", "Ferris"];

    // name 的类型是 &&str (对引用再借用)
    for name in names.iter() {
        match name { //
            // 模式匹配 &"Ferris" 匹配解构
            &"Ferris" => println!("There is a rustacean among us!"),
            _ => println!("Hello {}", name),
        }
    }
    // 循环结束后，names 仍然有效并可以使用
    println!("names after iter(): {:?}", names);

    // ----------------------------------------------------
    // 2. into_iter()：所有权转移 
    // 产生元素类型：T（元素本身）
    // 集合失去所有权（被移动/消耗）。循环后集合完全失效。   
    // 所有权转移：把数据转换/装载到新容器、消费数据（如发送到管道或存入数据库）。
    // ----------------------------------------------------
    let names_to_consume = vec!["Bob", "Frank", "Ferris"];

    // name 的类型直接是 &str (元素本身被移动)
    for name in names_to_consume.into_iter() {
        match name {
            "Ferris" => println!("There is a rustacean among us!"),
            _ => println!("Hello {}", name),
        }
    }
    // ----------------------------------------------------
    // 【动手实验 1】：尝试解开下面这行的注释，运行 cargo check 查看编译器报错
    // 这里会出现编译器E0382报错，因为 names_to_consume 的所有权已经被转移到 for 循环中，
    // 循环结束后 names_to_consume 不再有效。
    // ----------------------------------------------------
    // println!("names: {:?}", names_to_consume);

    // ----------------------------------------------------
    // 3. iter_mut()：可变借用，就地修改 
    // 产生元素类型：&mut T（元素的可变引用）
    // 集合保留所有权，但被独占可变借用。循环后集合仍可使用（存储着修改后的新值）。   
    // 就地修改：对集合内的每一项进行原位更新、状态重置等。
    // ----------------------------------------------------
    let mut names_to_modify = vec!["Bob", "Frank", "Ferris"];

    // name 的类型是 &mut &str (对元素的可变引用)
    for name in names_to_modify.iter_mut() {
        // 拿到的是 &mut &str 类型的 name，想要修改内部的 &str 值，需要使用 * 解引用操作符。
        // 使用 * 解引用操作符来修改内部值
        *name = match *name {
            "Ferris" => "There is a rustacean among us!", 
            _ => "Hello",
        };
    }
    println!("names after iter_mut(): {:?}", names_to_modify);

    // ----------------------------------------------------
    // 【动手实验 2】：写一个自己的 iter_mut 练习 
    // 请补全 todo!()：将 numbers 里的每一个偶数乘以 10，奇数保持不变！
    // ----------------------------------------------------
    let mut numbers = vec![1, 2, 3, 4, 5];
    for num in numbers.iter_mut() {
        if *num % 2 == 0 {
            *num *= 10;
        }
    }
    println!("Modified numbers: {:?}", numbers);
}