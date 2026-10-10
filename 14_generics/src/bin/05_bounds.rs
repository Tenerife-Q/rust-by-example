// src/bin/05_bounds.rs

use std::fmt::Debug;

// 定义一个 Trait：具有计算面积的能力
trait HasArea {
    fn area(&self) -> f64;
}

// ----------------------------------------------------
// 类型定义与 Trait 实现
// ----------------------------------------------------

// 1. 结构体 `Rectangle`：实现了 Debug 和 HasArea Trait
#[derive(Debug)]
struct Rectangle {
    length: f64,
    height: f64,
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.length * self.height
    }
}

// 2. 结构体 `Triangle`：未实现 Debug，也未实现 HasArea
#[allow(dead_code)]
struct Triangle {
    length: f64,
    height: f64,
}

// ----------------------------------------------------
// 带有 Trait Bounds 的泛型函数
// ----------------------------------------------------

// `T: Debug` 约束：类型 `T` 必须实现 `Debug` Trait，才能使用 `{:?}` 进行打印
fn print_debug<T: Debug>(t: &T) {
    println!("{:?}", t);
}

// `T: HasArea` 约束：类型 `T` 必须实现 `HasArea` Trait，才能在函数内部调用 `.area()` 方法
fn area<T: HasArea>(t: &T) -> f64 {
    t.area()
}

fn main() {
    let rectangle = Rectangle {
        length: 3.0,
        height: 4.0,
    };
    let _triangle = Triangle {
        length: 3.0,
        height: 4.0,
    };

    // 1. `rectangle` 实现了 `Debug` 和 `HasArea`，调用成功
    print_debug(&rectangle);
    println!("Area: {}", area(&rectangle));

    // 2. 验证 Trait Bound 编译期拦截机制：
    // 若取消下方的注释，编译时将抛出 E0277 错误：
    // `Triangle` 不满足 `Debug` / `HasArea` 的约束条件！
    //
    // print_debug(&_triangle);
    println!("Area: {}", area(&_triangle));

    println!("14.5 Bounds Trait 约束精读验证通过！");
}

/*
┌─────────────────────────────────────────────────────────┐
│                    Trait 接口契约定义                    │
│                   trait HasArea {                       │
│                       fn area(&self) -> f64;            │
│                   }                                     │
└──────────────┬───────────────────────────┬──────────────┘
               │ (通过 impl 实现)           │ (未实现!)
               ▼                           ▼
┌───────────────────────────┐ ┌───────────────────────────┐
│       struct Rectangle    │ │       struct Triangle     │
│   { length: f64, ... }    │ │   { length: f64, ... }    │
└──────────────┬────────────┘ └──────────────┬────────────┘
               │                             │
               │ (满足 T: HasArea 约束)       │ (违反 T: HasArea 约束)
               ▼                             ▼
┌─────────────────────────────────────────────────────────┐
│                    泛型约束函数（门禁）                  │
│               fn area<T: HasArea>(t: &T) -> f64         │
└──────────────┬───────────────────────────┬──────────────┘
               │                           │
               ▼                           ▼
        ✅ 编译通过与运行             ❌ 编译拦截 (E0277 报错!)
*/