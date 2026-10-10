// src/bin/03_implementation.rs

// 定义一个具象结构体 `Val`
struct Val {
    val: f64,
}

// 定义一个泛型结构体 `GenVal<T>`
struct GenVal<T> {
    gen_val: T,
}

// ----------------------------------------------------
// 1. 具象结构体的 impl 实现
// ----------------------------------------------------
impl Val {
    // 返回内部 `f64` 字段的不可变引用
    fn value(&self) -> &f64 {
        &self.val
    }
}

// ----------------------------------------------------
// 2. 泛型结构体的 impl 实现 (Generic Implementation)
// ----------------------------------------------------
// 注意：`impl` 关键字后面的 `<T>` 必须显式声明，
// 这样 Rust 才能识别出 `GenVal<T>` 中的 `T` 是泛型参数，而不是某个已存在的具体类型。
impl<T> GenVal<T> {
    // 返回内部泛型字段 `T` 的不可变引用
    fn value(&self) -> &T {
        &self.gen_val
    }
}

// ----------------------------------------------------
// 3. 补充：针对具体特例类型的 impl 实现 (Specialized Implementation)
// ----------------------------------------------------
// 为 `GenVal<i32>` 专门添加一个特定方法，其他类型的 `GenVal` 无法调用该方法
impl GenVal<i32> {
    fn double_value(&self) -> i32 {
        self.gen_val * 2
    }
}

fn main() {
    let x = Val { val: 3.0 };
    let y = GenVal { gen_val: 3i32 };
    let z = GenVal { gen_val: "Hello Rust" };

    // 调用统一泛型实现的 `.value()` 方法
    println!("x value: {}", x.value());
    println!("y value: {}", y.value());
    println!("z value: {}", z.value());

    // 调用特定特例实现的方法 (`GenVal<i32>`)
    println!("y doubled: {}", y.double_value());

    // 如果尝试对 `z` (`GenVal<&str>`) 调用 `double_value()` 则会在编译期报错：
    // z.double_value(); // Error: no method named `double_value` found for struct `GenVal<&str>`

    println!("14.3 Implementation 泛型实现精读验证通过！");
}