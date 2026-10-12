// src/bin/05_borrowing.rs
// 第 15 章：作用域规则 - 15.5 借用 (Borrowing)

// 该函数获取 Box 的所有权并销毁它
fn eat_box_i32(boxed_i32: Box<i32>) {
    println!("> [eat_box_i32] 销毁包含数值的 Box: {}", boxed_i32);
}

// 该函数仅借用一个 i32
fn borrow_i32(borrowed_i32: &i32) {
    println!("> [borrow_i32] 借用到的整型数值为: {}", borrowed_i32);
}

fn main() {
    println!("=== 1. 基础借用演示 ===");
    let boxed_i32 = Box::new(5_132);
    let stacked_i32 = 6_132;

    // 通过 & 传递引用，不获取所有权，因此可以多次借用
    borrow_i32(&boxed_i32);
    borrow_i32(&stacked_i32);

    // 获取 Box 内部数据的不可变引用
    let _ref_to_i32: &i32 = &boxed_i32;

    // 编译错误示范（若取消下面注释，编译器会报错）：
    // 无法在内部值被借用期间销毁拥有者 `boxed_i32`
    // eat_box_i32(boxed_i32);

    // 使用引用
    borrow_i32(_ref_to_i32);

    // `_ref_to_i32` 的作用域到此结束，不再被借用。
    // 此时 `boxed_i32` 可以安全地将所有权交出并被销毁。
    eat_box_i32(boxed_i32);
}