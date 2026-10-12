// src/bin/08_ref_pattern.rs
// 第 15 章：作用域规则 - 15.8 ref 模式 (The ref pattern)

#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn main() {
    println!("=== 2. ref 模式演示 ===");
    let c = 'Q';

    // 赋值左侧使用 ref 等同于右侧使用 &
    let ref ref_c1 = c;
    let ref_c2 = &c;
    println!("ref_c1 等于 ref_c2: {}", *ref_c1 == *ref_c2);

    let point = Point { x: 0, y: 0 };

    // 在解构结构体时使用 ref 获取字段引用
    let Point { x: ref ref_to_x, y: _ } = point;
    println!("通过 ref 获取到 x 字段的引用，其值为: {}", *ref_to_x);

    // 创建一个可变的 point 拷贝
    let mut mutable_point = point;

    // ref 可以与 mut 搭配使用来获取可变引用
    {
        let Point { x: _, y: ref mut mut_ref_to_y } = mutable_point;
        // 通过可变引用修改 mutable_point 的 y 字段
        *mut_ref_to_y = 1;
    }

    println!("原 point 是 ({}, {})", point.x, point.y);
    println!("修改后的 mutable_point 是 ({}, {})", mutable_point.x, mutable_point.y);

    // 包含指针（Box）的可变元组
    let mut mutable_tuple = (Box::new(5u32), 3u32);

    {
        // 解构 mutable_tuple，并通过 ref mut 改变最后一个元素的值
        let (_, ref mut last) = mutable_tuple;
        *last = 2u32;
    }

    println!("修改后的元组为: {:?}", mutable_tuple);
}