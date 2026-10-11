// src/bin/06_bounds_empty.rs

// 1. 定义三个具体的类单元结构体 (Unit Structs)
struct Cardinal; // 主红雀
struct BlueJay;  // 冠蓝鸦
struct Turkey;   // 火鸡

// 2. 定义两个没有任何方法声明的“空 Trait” (Empty / Marker Traits)
trait Red {}
trait Blue {}
trait Yellow {
    fn yall(&self) -> String;
}

// 3. 为不同的具象类型实现空 Trait (标记分类)
impl Red for Cardinal {}
impl Blue for BlueJay {}
impl Yellow for Turkey {
    fn yall(&self) -> String {
        String::from("gobble gobble")
    }
}

// Notice: Turkey 既没有实现 Red，也没有实现 Blue。

// 4. 泛型函数：要求泛型参数 `T` 必须实现 `Red` Trait (即使 Red 是空 Trait)
fn red<T: Red>(_s: &T) -> &'static str {
    "red"
}

// 泛型函数：要求泛型参数 `T` 必须实现 `Blue` Trait
fn blue<T: Blue>(_s: &T) -> &'static str {
    "blue"
}

fn main() {
    let cardinal = Cardinal;
    let blue_jay = BlueJay;
    let _turkey = Turkey;

    // ----------------------------------------------------
    // 空 Trait Bound 校验
    // ----------------------------------------------------

    // `cardinal` 实现了 `Red`，所以可以成功调用 `red()`
    println!("A cardinal is {}", red(&cardinal));

    // `blue_jay` 实现了 `Blue`，所以可以成功调用 `blue()`
    println!("A blue jay is {}", blue(&blue_jay));

    // ----------------------------------------------------
    // 验证编译期类型安全拦截：
    // ----------------------------------------------------
    // 1. `cardinal` 没有实现 `Blue`，试图调用 `blue(&cardinal)` 会报 E0277 错误：
    // println!("A cardinal is {}", blue(&cardinal));

    // 2. `_turkey` 既没实现 `Red` 也没实现 `Blue`，试图调用 `red(&_turkey)` 会报 E0277 错误：
    // println!("A turkey is {}", red(&_turkey));

    println!("A yellow turkey says {}", _turkey.yall());

    println!("14.5.1 Testcase: empty bounds 精读验证通过！");
}