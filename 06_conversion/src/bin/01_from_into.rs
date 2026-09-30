// ch06_conversion/src/bin/01_from_into.rs

//! # 01_from_into: Rust 中的无损类型转换 Trait 机制
//!
//! ## 1. 核心知识点与原理剖析
//! - **显式转换原则**：Rust 不支持隐式类型转换。为了提供标准化、无损且符合人体工学的类型转换，
//!   标准库提供了 `From` 与 `Into` 这对互补 Trait。

//! - **From Trait**：定义“如何从类型 T 构建自身”。属于静态关联函数/工厂构造函数视角。
//!   语法：TargetType::from(source)
//! - **Into Trait**：定义“如何将自身转换为目标类型”。属于实例方法视角（接收 `self` 所有权）。
//!   语法：source.into()。

//! - **标准库 Blanket Implementation (覆盖实现)**：
//!   标准库 `core` 中包含如下泛型实现：
//!   ```rust
//!   impl<T, U> Into<U> for T
//!   where
//!       U: From<T>,
//!   {
//!       fn into(self) -> U {
//!           U::from(self)
//!       }
//!   }
//!   ```
//!   这意味着：只要为类型 `U` 实现了 `From<T>`，标准库就会**自动**为 `T` 实现 `Into<U>`。
//!   因此，在实际开发中**永远优先实现 `From`**，不需要也不应该手动去实现 `Into`。
//!
//! ## 2. 孤儿规则 (Orphan Rule) 简述
//! - 要为类型 `Target` 实现 Trait `TargetTrait`，
//!   则 `TargetTrait` 或 `Target` 中**必须至少有一个是在当前 crate（包）内定义的**。
//! - 目的：防止第三方库与本地库对同一类型重复实现同一 Trait，导致编译器歧义。

use std::convert::From;

#[derive(Debug, PartialEq)]
struct Number {
    value: i32,
}

// -----------------------------------------------------------------------------
// 实现 From<i32> for Number
// -----------------------------------------------------------------------------
// 根据孤儿规则：`Number` 是我们当前 crate 定义的类型，符合规则。
// 一旦实现了 From<i32>，标准库会自动通过 Blanket Implementation 为 i32 实现 Into<Number>。
impl From<i32> for Number {
    fn from(item: i32) -> Self {
        Number { value: item }
    }
}

// -----------------------------------------------------------------------------
// 【踩坑分析：为什么不能再手动 impl Into<Number> for i32？】
// -----------------------------------------------------------------------------
// 如果你解除下面代码的注释并尝试编译，会触发编译器报错 `E0119` (conflicting implementations)：
//
// impl Into<Number> for i32 {
//     fn into(self) -> Number {
//         Number { value: self }
//     }
// }
//
// 报错原因：
// 因为上面已经写了 `impl From<i32> for Number`，标准库已经隐式生成了 `impl Into<Number> for i32`。
// 如果你手动再写一次，编译器会发现类型 `i32` 存在两个完全相同的 `Into<Number>` 实现，引发重叠冲突。

// -----------------------------------------------------------------------------
// 实际场景应用：利用 `Into` 作为泛型函数参数界限 (Trait Bound)
// -----------------------------------------------------------------------------
/// 一个可以接收任何能转换（into）为 String 的类型的函数。
/// 这能极大提升 API 的易用性，调用方传 `&str` 或 `String` 都可以，无需在外部手动转换。
fn print_message<S: Into<String>>(msg: S) {
    let content: String = msg.into();
    println!("Message: {}", content);
}

fn main() {
    // -------------------------------------------------------------------------
    // A. 标准库原生的 From 例子 (&str -> String)
    // -------------------------------------------------------------------------
    let my_str: &str = "hello";
    let my_string: String = String::from(my_str);
    println!("Standard From: {}", my_string);

    // -------------------------------------------------------------------------
    // B. 自定义类型的 From 调用
    // -------------------------------------------------------------------------
    let num_from = Number::from(30);
    println!("Custom From: {:?}", num_from);

    // -------------------------------------------------------------------------
    // C. 自动获取的 Into 调用
    // -------------------------------------------------------------------------
    let int_val: i32 = 5;

    // 编译器规则：调用 .into() 必须指定变量的显式类型 `Number`，
    // 因为 .into() 是泛型方法，编译器无法仅靠 `int_val.into()` 自动推导目标类型。
    // 如果写成 `let num_into = int_val.into();`，会报 E0282 (type annotations needed)。
    let num_into: Number = int_val.into();
    println!("Auto Into: {:?}", num_into);

    assert_eq!(num_from, Number { value: 30 });
    assert_eq!(num_into, Number { value: 5 });

    // -------------------------------------------------------------------------
    // D. 体验泛型 API 中 Into 的灵活性
    // -------------------------------------------------------------------------
    print_message("hello rust"); // 传入 &str
    print_message(String::from("hello world")); // 传入 String
}