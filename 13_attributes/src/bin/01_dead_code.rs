// 13.1 死代码警告抑制 (dead_code)
// 本例展示如何使用 Outer Attribute `#[allow(dead_code)]` 抑制 Rust 编译器的死代码 Lint 警告。

fn used_function() {
    println!("调用了 used_function()");
}

// `#[allow(dead_code)]` 属于外属性 (Outer Attribute)，仅对其紧随其后的 Item 生效。
// 此处用于告知编译器：即使 unused_function 未被任何地方调用，也不要发出 warnings。
#[allow(dead_code)]
fn unused_function() {
    println!("该函数未在控制流中使用，但警告已被抑制");
}

// 修改要求：请为此处未使用的函数添加属性以消除编译器警告
#[allow(dead_code)]
fn noisy_unused_function() {
    println!("消除此函数的死代码警告");
}

fn main() {
    // 仅调用了 used_function
    used_function();
}