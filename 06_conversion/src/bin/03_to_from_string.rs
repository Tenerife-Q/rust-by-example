// ch06_conversion/src/bin/03_to_from_string.rs

//! # 03_to_from_string: 与 String / &str 的双向转换及底层原理
//!
//! ## 核心设计与底层规则
//! 1. 类型 -> String: 优先实现 `fmt::Display`，标准库会通过 Blanket Implementation 自动为你提供 `ToString` Trait（及 `.to_string()` 方法）。
//! 2. String/&str -> 类型: 为类型实现 `std::str::FromStr`，即可直接在字符串切片上调用 `.parse()` 方法。
//! 3. `.parse()` 的源码原理：
//!    - `.parse()` 是定义在 `str` 原生切片类型上的泛型方法：`pub fn parse<F: FromStr>(&self) -> Result<F, F::Err>`。
//!    - 其内部实现仅仅是转发调用 `FromStr::from_str(self)`。因此 `parse()` 是语法糖，`FromStr` 是底层 Trait。
//!    - `String` 能调用 `.parse()` 是因为 `Deref` 强制隐式类型转换（String -> &str）。
//! 4. `fmt::Formatter<'_>` 中的 `<'_>`：
//!    - 代表“匿名生命周期 (Anonymous Lifetime)”。`Formatter` 结构体内部持有借用引用，带有生命周期参数。
//!    - 写上 `<'_>` 是明确告知编译器此处省略了生命周期，比隐藏不写更符合新版 Rust 规范。

use std::fmt;
use std::num::ParseIntError; // 解析整数失败时的标准库错误类型
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Circle {
    radius: i32,
}

// -----------------------------------------------------------------------------
// 1. 类型 -> String：实现 fmt::Display
// -----------------------------------------------------------------------------
impl fmt::Display for Circle {
    // `Formatter<'_>` 中的 `<'_>` 表示显式标注省略的生命周期参数，表明 Formatter 内部包含借用引用
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Circle of radius {}", self.radius)
    }
}

// -----------------------------------------------------------------------------
// 2. String -> 类型：实现 std::str::FromStr
// -----------------------------------------------------------------------------
impl FromStr for Circle {
    // 只要为自定义类型实现了 std::str::FromStr，就可以直接在字符串/切片上调用 .parse() 方法。
    // 指定关联类型 Err：ParseIntError 是标准库中用于表示整数解析错误的类型
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // s.trim() 去除首尾空白，然后调用 parse() 将字符串解析为 i32
        match s.trim().parse::<i32>() {
            Ok(num) => Ok(Circle { radius: num }),
            Err(e) => Err(e),
        }
    }
}

fn main() {
    // -------------------------------------------------------------------------
    // A. 验证 Circle -> String (通过 Display 获取 to_string)
    // -------------------------------------------------------------------------
    let circle = Circle { radius: 6 };

    // 推荐做法：Display 直接在 println! 中输出，避免不必要的内存分配
    println!("Display 格式化直接输出: {}", circle);

    // 显式调用 to_string() 生成全新内存中的 String 对象（Clippy 在 println! 中会警告 redundant to_string）
    println!("Automatic to_string: {}", circle.to_string());
    assert_eq!(circle.to_string(), "Circle of radius 6");

    // -------------------------------------------------------------------------
    // B. 验证 String / &str -> Circle (通过 FromStr 获取 parse)
    // -------------------------------------------------------------------------
    // 方式 1：显式变量类型标注（编译器根据等号左边推导 parse::<Circle>）
    let parsed_circle: Circle = " 42 ".parse().unwrap();

    // 方式 2：使用 Turbofish 语法 ::<Circle> 显式指定泛型参数
    let turbo_parsed_circle = "10".parse::<Circle>().unwrap();

    assert_eq!(parsed_circle, Circle { radius: 42 });
    assert_eq!(turbo_parsed_circle, Circle { radius: 10 });

    // -------------------------------------------------------------------------
    // C. 动手练习区实操验证
    // -------------------------------------------------------------------------
    // 练习 1：使用 Turbofish 语法解析字符串 "100" 为 i32 类型
    let val_i32: i32 = "100".parse().unwrap();
    let val_i32_turbofish = "100".parse::<i32>().unwrap();
    assert_eq!(val_i32, val_i32_turbofish);

    /*
    .parse() 方法的源码原理：
    pub fn parse<F: FromStr>(&self) -> Result<F, F::Err>
    {
        F::from_str(self)
    }
    也就是说，.parse() 是一个语法糖，底层调用了 FromStr::from_str(self)。
    由于 String 类型实现了 Deref Trait，能够强制隐式转换为 &str，因此 String 也可以调用 .parse()。
    例如：
    let s: String = "123".to_string();
    let num: i32 = s.parse().unwrap(); // String -> &str -> parse
    这就是为什么 String 类型也能调用 .parse() 的原因。

    .parse()返回Result<T, Err>
    其中 T 是你希望解析的目标类型，Err 是解析失败时的错误类型。
    .unwrap() 方法会在 Result 是 Ok(val)直接解包取出里面的val，如果是 Err 则会 panic。
    使用场景：
    1. 当你确定字符串一定能成功解析为目标类型时，可以使用 .unwrap()，例如在测试或示例代码中。
    2. 在生产代码中，建议使用 match 或 if let 来处理 Result，避免 panic。
    例如：
    match "123".parse::<i32>() {
        Ok(num) => println!("Parsed number: {}", num),
        Err(e) => println!("Failed to parse: {}", e),
    }
    这样可以优雅地处理解析失败的情况，而不是直接 panic。
    */

    // 练习 2：尝试解析合法与不合法的字符串为 Circle，并观察 Result
    let valid_parse: Result<Circle, ParseIntError> = " 25".parse();
    let invalid_parse: Result<Circle, ParseIntError> = "abc".parse();

    println!("练习 1 结果: {}", val_i32);
    println!("练习 2 成功解析: {:?}", valid_parse);
    println!("练习 2 失败解析: {:?}", invalid_parse);

    assert_eq!(valid_parse, Ok(Circle { radius: 25 }));
    assert!(invalid_parse.is_err());
}