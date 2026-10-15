// src/bin/02_derive.rs

// `Centimeters`，一个可以被比较的元组结构体
#[derive(PartialEq, PartialOrd)]
struct Centimeters(f64);

// `Inches`，一个可以被打印的元组结构体[cite: 5, 6]
#[derive(Debug)]
struct Inches(i32);

impl Inches {
    fn to_centimeters(&self) -> Centimeters {
        // 这里参数&self是语法糖，等价于 `self: &Self`，表示方法的调用者是一个不可变借用的 `Inches` 实例。
        let &Inches(inches) = self; // 所以这里=self就是= &Self, 也就是&Inches(inches) = &Inches(inches)
        // 解构 `Inches` 结构体 模式匹配
        // 等价于 let Inches(inches) = *self;
        // 等价于 let inches = self.0;
        Centimeters(inches as f64 * 2.54)
    }
}

// `Seconds`，一个没有任何额外属性的元组结构体
struct Seconds(i32);

fn main() {
    let _one_second = Seconds(1);

    // 错误！`Seconds` 无法被打印；因为它没有实现 `Debug` 特征
    // println!("One second looks like: {:?}", _one_second);

    // 错误！`Seconds` 无法被比较；因为它没有实现 `PartialEq` 特征
    // let _this_is_true = (_one_second == _one_second);

    let foot = Inches(12);
    println!("One foot equals {:?}", foot);

    let meter = Centimeters(100.0);

    let cmp = if foot.to_centimeters() < meter {
        "smaller"
    } else {
        "bigger"
    };

    println!("One foot is {} than one meter.", cmp);
}