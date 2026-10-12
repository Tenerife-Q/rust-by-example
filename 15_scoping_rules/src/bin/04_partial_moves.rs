// src/bin/04_partial_moves.rs
// 第 15 章：作用域规则 - 15.4 部分移动 (Partial moves)

#[derive(Debug)]
struct Person {
    name: String,
    age: Box<u8>,
}

fn main() {
    println!("=== 部分移动（Partial moves）演示 ===");

    let person = Person {
        name: String::from("Alice"),
        age: Box::new(20),
    };

    // 解构 person：
    // - `name` 字段被按值移出（Move）
    // - `age` 字段通过 `ref age` 被借用（Reference，未被移走）
    let Person { name, ref age } = person;

    println!("被移出的 name 字段：{}", name);
    println!("被借用的 age 字段：{}", age);

    // 编译错误示范（如果取消注释，编译器会报错：borrow of partially moved value: `person`）
    // 原因是 `person` 已经发生了部分移动，不能再作为整体被访问：
    // println!("完整结构体 person: {:?}", person);

    // 但是，未被移走的字段（如 person.age，因为它是通过 ref 借用而不是直接移出）依然可以独立访问！
    println!("通过未移动的子字段访问 age: {}", person.age);
}