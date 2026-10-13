// src/bin/14_traits.rs

// 1. 一个带有生命周期标注的结构体
#[derive(Debug)]
struct Borrowed<'a> {
    x: &'a i32,
}

// 2. 为结构体实现特征时，需要显式为 `impl` 标注生命周期参数
impl<'a> Default for Borrowed<'a> {
    fn default() -> Self {
        // 这里返回一个具有静态生存期的字面量引用（通过常量提升或静态生命周期隐式转换）
        Self {
            x: &10,
        }
    }
}

fn main() {
    // 调用实现了 Default 特征的 Borrowed 类型
    let b: Borrowed = Default::default();
    println!("b is {:?}", b);

    println!("Traits lifetime analysis completed successfully.");
}