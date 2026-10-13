// src/bin/11_functions.rs

// 1. 一个输入引用，其生命周期 `'a` 必须至少和函数的执行期一样长。
fn print_one<'a>(x: &'a i32) {
    println!("`print_one`: x is {}", x);
}

// 2. 带有生命周期的可变引用（Mutable references）
fn add_one<'a>(x: &'a mut i32) {
    *x += 1;
}

// 3. 多个具有不同生命周期的输入参数
fn print_multi<'a, 'b>(x: &'a i32, y: &'b i32) {
    println!("`print_multi`: x is {}, y is {}", x, y);
}

// 4. 返回从输入中传入的引用，必须返回正确的生命周期（此处返回与 `x` 相同的 `'a`）
fn pass_x<'a, 'b>(x: &'a i32, _y: &'b i32) -> &'a i32 {
    x
}

// 5. 错误示范（已被注释）：
// fn invalid_output<'a>() -> &'a String {
//     // 错误原因：`String::from("foo")` 在函数内部创建了一个局部 `String` 堆内存对象，
//     // 随后对其取引用并返回。当函数退出时，`String` 被销毁，导致返回指向失效数据的引用。
//     &String::from("foo")
// }

fn main() {
    let x = 7;
    let y = 9;

    // 测试单引用与多引用函数
    print_one(&x);
    print_multi(&x, &y);

    // 测试带引用的返回值
    let z = pass_x(&x, &y);
    print_one(z);

    // 测试可变引用的生命周期
    let mut t = 3;
    add_one(&mut t);
    print_one(&t);

    println!("Functions lifetime analysis completed successfully.");
}
