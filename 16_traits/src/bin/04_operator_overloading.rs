// src/bin/04_operator_overloading.rs

use std::ops;

struct Foo;
struct Bar;

#[derive(Debug)]
struct FooBar;

#[derive(Debug)]
struct BarFoo;

// `std::ops::Add` 特征用于指定 `+` 运算符的功能。
// 在这里，我们为 `Foo` 实现 `Add<Bar>`，以支持右操作数（RHS）类型为 `Bar` 的加法。
// 以下代码块实现了具体的操作：Foo + Bar = FooBar
impl ops::Add<Bar> for Foo {
    type Output = FooBar;
    // add方法是Add特征的核心方法，它定义了当我们使用 `+` 运算符时，如何将 `Foo` 和 `Bar` 组合成一个新的 `FooBar` 实例。
    fn add(self, rhs: Bar) -> FooBar {
        println!("> Foo.add(Bar) was called");
        FooBar
    }
}

// 通过反转类型，我们实现了非交换加法（Non-commutative addition）。
// 在这里，我们为 `Bar` 实现 `Add<Foo>`，以支持右操作数类型为 `Foo` 的加法。
// 该代码块实现了操作：Bar + Foo = BarFoo
impl ops::Add<Foo> for Bar {
    type Output = BarFoo;

    fn add(self, rhs: Foo) -> BarFoo {
        println!("> Bar.add(Foo) was called");
        BarFoo
    }
}

fn main() {
    // 这里是语法糖，`Foo + Bar` 实际上会被编译器转换为 `Foo.add(Bar)`。
    println!("Foo + Bar = {:?}", Foo + Bar);
    println!("Bar + Foo = {:?}", Bar + Foo);
}