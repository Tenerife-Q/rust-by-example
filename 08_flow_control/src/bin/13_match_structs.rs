// ch08_flow_control/src/bin/13_match_structs.rs
//! 8.5.5 Destructuring Structs (结构体解构) 精读

struct Foo {
    x: (u32, u32),
    y: u32,
}

struct Bar {
    foo: Foo,
}

fn main() {
    let foo = Foo { x: (1, 2), y: 3 };

    // 1. 在 match 中解构结构体
    match foo {
        // 解构 x 元组的第一个元素为 1，第二个元素绑定给 b，y 绑定给 y
        Foo { x: (1, b), y } => println!("First of x is 1, b = {}, y = {}", b, y),

        // 可以改变解构字段的顺序，并使用 y: new_y 进行重命名
        Foo { y: 2, x: i } => println!("y is 2, i = {:?}", i),

        // 使用 .. 忽略结构体中的其他字段（此处忽略 x）
        Foo { y, .. } => println!("y = {}, we don't care about x", y),
    }

    // 2. 直接在 let 赋值语句中解构结构体
    let faa = Foo { x: (1, 2), y: 3 };
    let Foo { x: x0, y: y0 } = faa;
    println!("Outside: x0 = {:?}, y0 = {}", x0, y0);

    // 3. 嵌套结构体解构
    let bar = Bar { foo: Foo { x: (10, 20), y: 30 } };
    let Bar { foo: Foo { x: nested_x, y: nested_y } } = bar;
    println!("Nested: nested_x = {:?}, nested_y = {}", nested_x, nested_y);
}