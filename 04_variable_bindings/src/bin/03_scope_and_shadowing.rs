// 文件位置: ch04_variable_bindings/src/bin/03_scope_and_shadowing.rs
// 调试命令: cargo run -p ch04_variable_bindings --bin 03_scope_and_shadowing

fn main() {
    // -----------------------------------------------------------------
    // 1. 作用域 (Scope) 与生存期基础
    // -----------------------------------------------------------------
    let long_lived_binding = 1; // 作用域属于整个 main 函数

    {
        // 这是一个独立的内部作用域块 (Block)
        let short_lived_binding = 2; // 只存在于该花括号内
        println!("inner short: {}", short_lived_binding); // 正常访问
        println!("inner long: {}", long_lived_binding);   // 外部作用域的变量在内部依然可见
    } // short_lived_binding 在这里出局 (Out of scope) 并被自动销毁

    // 错误代码示例（解开注释将导致编译错误 [E0425]）：
    // println!("outer short: {}", short_lived_binding); // Error: cannot find value `short_lived_binding` in this scope

    println!("outer long: {}\n", long_lived_binding); // 正常访问

    // -----------------------------------------------------------------
    // 2. 嵌套作用域中的变量遮蔽 (Shadowing in Nested Scopes) 同名变量
    // -----------------------------------------------------------------
    let shadowed_binding = 1; // 外部声明

    {
        println!("before being shadowed: {}", shadowed_binding); // 输出 1

        // 内部作用域声明了同名变量，遮蔽了外部的 shadowed_binding
        // 注意：这里甚至改变了类型，从 i32 变成了 &str！
        let shadowed_binding = "abc";

        println!("shadowed in inner block: {}", shadowed_binding); // 输出 "abc"
    }

    // 离开内部作用域后，内部的 shadowed_binding ("abc") 自动销毁
    // 外部原有的 shadowed_binding (1) 重新显现！
    println!("outside inner block: {}", shadowed_binding); // 输出 1

    // -----------------------------------------------------------------
    // 3. 同一作用域内的变量遮蔽 (Shadowing in Same Scope)
    // -----------------------------------------------------------------
    // 重新用 let 声明，遮蔽之前的 shadowed_binding (1)
    let shadowed_binding = 2;
    println!("shadowed in outer block: {}", shadowed_binding); // 输出 2

    // -----------------------------------------------------------------
    // 4. 经典对比：Shadowing (遮蔽) vs Mutation (可变修改)
    // -----------------------------------------------------------------
    let space = "   ";
    let space = space.len(); // 【遮蔽】：合法！类型从 &str 变为 usize

    let mut _mut_space = "   ";
    // _mut_space = _mut_space.len(); // 【错误】：非法！`mut` 重新赋值绝不能改变变量类型
    println!("space length via shadowing: {}", space);
    //前者通过 let 创建了一个全新的 usize 类型绑定；
    //后者是试图向现有的 &str 类型内存重新写入一个 usize 值，违反了 Rust 静态强类型的规则！
}

/*

作用域块（Scope & Blocks）（★★★★★）：
变量绑定的生存期被限制在声明它的代码块（Block）内，
即由一对花括号 {} 包裹的区域。   
当程序执行离开代码块时，该作用域内声明的变量会被自动销毁（Drop/Deallocate）。
这是 Rust 实现 RAII（资源获取即初始化）和无垃圾回收（GC）自动内存管理的基础。   

变量遮蔽（Shadowing）（★★★★★）：
Rust 允许在同一作用域或嵌套作用域中，用 let 重新声明同名变量。   
遮蔽与可变性 (mut) 的本质区别：
重新赋值 (mut)：修改的是同一个内存位置/同一个变量的值，不能改变类型。
变量遮蔽 (let)：创建了一个全新的变量，可以改变类型、改变可变性 (mut)，甚至在内部作用域临时“隐藏”外部同名变量。   