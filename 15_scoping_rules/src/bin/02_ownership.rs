// src/bin/02_ownership.rs
// 第 15 章：作用域规则 - 15.2 所有权与移动 (Ownership and moves)

// 该函数接管了 Box<i32> 的所有权
fn destroy_box(c: Box<i32>) {
    println!("> [destroy_box] 正在销毁包含数值 {} 的 Box", c);
    // 函数结束时，`c` 离开作用域，其拥有的堆内存在此被自动释放
}

fn main() {
    println!("=== 1. 栈上数据的 Copy 语义 ===");
    let x: u32 = 5;
    // `x` 的值被复制到 `y` 中，栈上的基本类型实现了 Copy 特征
    let y = x;
    println!("x 的值为：{}，y 的值为：{}（两者可独立使用）", x, y);

    println!("\n=== 2. 堆上数据的 Move（移动）语义 ===");
    let a = Box::new(1024);
    println!("a 初始指向的堆内存数据为：{}", a);

    // 将 `a` 的所有权移动给 `b`
    // 注意：这里复制的是指针地址、长度和容量（栈上的元数据），而不是堆上的真实数据
    let b = a;
    println!("所有权已转移给 b，b 包含的内容为：{}", b);

    // 编译错误示范（如果取消下面注释，编译器会报错：use of moved value: `a`）
    // 编译器通过阻止通过 `a` 访问，防止了双重释放和悬垂指针！
    // println!("尝试访问原所有者 a: {}", a);

    println!("\n=== 3. 函数传参引起的所有权转移 ===");
    // 将 `b` 的所有权通过函数参数传递进去
    destroy_box(b);

    // 编译错误示范（如果取消下面注释，同样会报错：use of moved value: `b`）
    // println!("尝试在销毁后访问 b: {}", b);
}