// src/bin/07_aliasing.rs
// 第 15 章：作用域规则 - 15.7 别名 (Aliasing)

struct Point { x: i32, y: i32, z: i32 }

fn main() {
    println!("=== 1. 别名与借用规则演示 ===");
    let mut point = Point { x: 0, y: 0, z: 0 };

    // 创建多个不可变借用
    let borrowed_point = &point;
    let another_borrow = &point;

    // 数据可以通过多个不可变引用和原始所有者同时安全访问
    println!("Point has coordinates: ({}, {}, {})",
        borrowed_point.x, another_borrow.y, point.z);

    // 编译错误示范（若取消下面注释会报错）：
    // 不能将 point 借用为可变，因为它当前正被作为不可变引用借用
    // let mutable_borrow = &mut point;

    // 再次使用不可变借用的值
    println!("Point has coordinates: ({}, {}, {})",
        borrowed_point.x, another_borrow.y, point.z);

    // 不可变引用到此不再被使用，因此可以重新借用一个可变引用
    let mutable_borrow = &mut point;

    // 通过可变引用修改数据
    mutable_borrow.x = 5;
    mutable_borrow.y = 2;
    mutable_borrow.z = 1;

    // 编译错误示范（若取消下面注释会报错）：
    // 不能将 point 借用为不可变，因为它当前正被作为可变引用借用
    // let y = &point.y;

    // 编译错误示范（若取消下面注释会报错）：
    // println! 获取不可变引用，此时不能再直接读取 point.z，因为存在活跃的可变引用
    // println!("Point Z coordinate is {}", point.z);

    // 可以！可变引用可以作为不可变引用传递给 println! 打印
    println!("Point has coordinates: ({}, {}, {})",
        mutable_borrow.x, mutable_borrow.y, mutable_borrow.z);

    // 可变引用不再使用后，可以再次安全地进行不可变借用
    let new_borrowed_point = &point;
    println!("Point now has coordinates: ({}, {}, {})",
        new_borrowed_point.x, new_borrowed_point.y, new_borrowed_point.z);
}