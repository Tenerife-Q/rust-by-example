// src/bin/18_elision.rs
// 15.18 节：生命周期省略 (Elision)

// 1. 省略输入的生命周期
// `elided_input` 和下方显式标注的 `annotated_input` 具有完全等价的函数签名，
// 因为输入的生命周期会被编译器自动推导并隐式补全
fn elided_input(x: &i32) {
    println!("`elided_input`: {}", x);
}

fn annotated_input<'a>(x: &'a i32) {
    println!("`annotated_input`: {}", x);
}

// 2. 省略输入与输出的生命周期
// `elided_pass` 接收一个引用并返回一个引用，编译器根据“规则 2”自动将其展开
fn elided_pass(x: &i32) -> &i32 {
    x
}

fn annotated_pass<'a>(x: &'a i32) -> &'a i32 {
    x
}

fn main() {
    let x = 3;

    // 测试省略标注的输入函数
    elided_input(&x);
    annotated_input(&x);

    // 测试省略标注的返回值函数
    println!("`elided_pass` result: {}", elided_pass(&x));
    println!("`annotated_pass` result: {}", annotated_pass(&x));

    println!("Lifetime elision analysis completed successfully.");
    println!("🎉 恭喜！《Rust by Example》第 15 章【作用域规则】全部小节圆满通关！");
}