// src/bin/03_mutability.rs
// 第 15 章：作用域规则 - 15.3 可变性 (Mutability)

fn main() {
    println!("=== 1. 所有权转移时改变可变性 ===");

    // 创建一个不可变的 Box
    let immutable_box = Box::new(5u32);
    println!("immutable_box 初始值：{}", immutable_box);

    // 编译错误示范：不能直接修改不可变 Box 的内容
    // *immutable_box = 4;

    // 通过移动 Box 的所有权到一个带有 `mut` 的新变量中，从而改变其可变性
    let mut mutable_box = immutable_box;
    println!("所有权转移后，mutable_box 的值：{}", mutable_box);

    // 修改解引用后的堆内存数据
    *mutable_box = 4;
    println!("修改后，mutable_box 的最新值：{}", mutable_box);
}