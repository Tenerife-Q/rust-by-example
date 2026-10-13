// src/bin/16_coercion.rs
// 15.16 节：生命周期强制转换与变迁 (Coercion)

// 1. 隐式生命周期收窄与转换
// Rust 编译器会自动推导出一个尽可能短的生命周期，
// 并将传入的两个引用强制转换（Coerce）到该短生命周期下工作。
fn multiply<'a>(first: &'a i32, second: &'a i32) -> i32 {
    *first * *second
}

// 2. 显式声明生命周期包含关系与强制转换 (`'a: 'b`)
// 语法 `'a: 'b` 表示：生命周期 `'a` 至少和 `'b` 一样长。
// 这里我们接收一个长生命周期的 `&'a i32` 和一个短生命周期的 `&'b i32`，
// 并将结果作为短生命周期 `&'b i32` 返回（利用了长生命周期向短生命周期的强制转换能力）。
fn choose_first<'a: 'b, 'b>(first: &'a i32, _second: &'b i32) -> &'b i32 {
    first
}

fn main() {
    let first = 2; // 拥有较长生命周期的变量（在外层定义，贯穿整个 main）

    {
        let second = 3; // 拥有较短生命周期的变量（仅在内层大括号内有效）

        // 测试 1：隐式生命周期强制转换
        // `first` 的长生命周期被隐式缩短，与 `second` 适配并完成乘法运算。
        let product = multiply(&first, &second);
        println!("The product is {}", product);

        // 测试 2：显式声明 `'a: 'b` 的强制转换
        // `choose_first` 接收外层的 `&first` ('a) 和内层的 `&second` ('b)。
        // 因为 `'a: 'b` 成立，长生命周期的引用被成功强制转换（Coerce）为 `&'b i32` 返回。
        let chosen = choose_first(&first, &second);
        println!("{} is the first (coerced to shorter lifetime)", chosen);
    } // 内层作用域结束，second 被销毁

    println!("First variable is still fully accessible outside: {}", first);
}