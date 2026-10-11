// src/bin/07_multiple_bounds.rs

use std::fmt::{Debug, Display};

// ----------------------------------------------------
// 1. 使用 `+` 语法糖为一个泛型参数指定多重约束
// ----------------------------------------------------
// 要求类型 `T` 必须同时实现 `Debug` 和 `Display` Traits。
// 只有同时满足这两个 Bound 的类型才能作为实参传入。
fn compare_prints<T: Debug + Display>(t: &T) {
    println!("Debug: `{:?}`", t);
    println!("Display: `{}`", t);
}

// ----------------------------------------------------
// 2. 为多个独立的泛型参数分别指定不同的约束
// ----------------------------------------------------
// 泛型参数 `T` 必须实现 `Debug`，泛型参数 `U` 也必须实现 `Debug`。
// `T` 和 `U` 可以是相同的具体类型，也可以是不同的具体类型。
fn compare_types<T: Debug, U: Debug>(t: &T, u: &U) {
    println!("t: `{:?}`", t);
    println!("u: `{:?}`", u);
}

fn main() {
    let string = "words";
    let array = [1, 2, 3];
    let vec = vec![1, 2, 3];

    // ----------------------------------------------------
    // 多重约束函数调用测试
    // ----------------------------------------------------

    // `&str` 类型同时实现了 `Debug` 和 `Display`，满足多重约束 `T: Debug + Display`
    compare_prints(&string);

    // 验证 Trait Bound 编译期拦截机制：
    // 原生数组 `[i32; 3]` 实现了 `Debug`，但未实现 `Display`。
    // 若取消下方的注释，编译时将抛出 E0277 错误：`[i32; 3]` doesn't implement `std::fmt::Display`
    // compare_prints(&array);

    // ----------------------------------------------------
    // 多泛型参数函数调用测试
    // ----------------------------------------------------

    // `array` (`[i32; 3]`) 和 `vec` (`Vec<i32>`) 都实现了 `Debug`，因此满足 `T: Debug, U: Debug`
    compare_types(&array, &vec);

    println!("14.6 Multiple bounds 多重约束精读验证通过！");
}