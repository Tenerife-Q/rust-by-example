// src/bin/10_explicit_annotation.rs

// 1. 正常的多生命周期标注函数
// `print_refs` 接收两个对 i32 的引用，分别具有不同的生命周期 `'a` 和 `'b`。
// 这两个生命周期必须都至少和函数 `print_refs` 的执行期一样长。
// 生命周期参数的默认膨胀 defalt to `'static`，因此如果没有显式标注或者约束，
// 编译器会假设它们是 `'static` 生命周期。
fn print_refs<'a, 'b>(x: &'a i32, y: &'b i32) {
    println!("x is {} and y is {}", x, y);
}

// 2. 演示生命周期强制转换失败与悬垂指针防范的经典函数
fn failed_borrow<'a>() {
    let _x = 12; // `_x` 是栈上的局部变量，生命周期仅限于此函数体内

    // 编译错误点：
    // 试图将局部变量 `_x` 的短生命周期借用（`&_x`），强制标注并赋给一个要求活得更久（甚至到 'a/'static）的引用 `_y`。
    // 
    // 原文解析：
    // "Attempting to use the lifetime 'a as an explicit type annotation inside the function 
    // will fail because the lifetime of &_x is shorter than that of _y. 
    // A short lifetime cannot be coerced into a longer one."
    // 
    // 如果你取消下面这行代码的注释，cargo check 将直接报错 E0597 (`_x does not live long enough`)：
    // let _y: &'a i32 = &_x;
}

fn main() {
    let (four, nine) = (4, 9);

    // 传入外部长生命周期的变量引用，安全！
    print_refs(&four, &nine);

    // 调用会触发生命周期约束检查的函数
    failed_borrow();

    println!("Explicit annotation analysis completed successfully.");
}