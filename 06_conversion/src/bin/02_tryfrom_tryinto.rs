// ch06_conversion/src/bin/02_tryfrom_tryinto.rs

//! # 02_tryfrom_tryinto: 带错误处理的可失败类型转换与语法细节剖析
//!
//! ## 1. 核心知识点与原理
//! - **可失败转换 (Fallible Conversion)**：当类型转换依赖前提条件时（范围检查、格式校验），
//!   必须使用 `TryFrom` / `TryInto`，返回值强制绑定为 `Result<Self, Self::Error>`。
//! - **关联类型 `type Error`**：`TryFrom` Trait 中定义的关联类型 (Associated Type)。
//!   实现该 Trait 时必须显式指定具体的错误类型（如 `String`、`()` 或自定义错误结构体）。
//! - **派生宏 `#[derive(PartialEq)]`**：Rust 中的类型比较运算符 (`==`, `!=`) 是通过 `PartialEq` Trait 实现的。
//!   在断言 `assert_eq!` 中，两个比较的对象必须实现 `PartialEq`。
//! - **迭代器方法与闭包**：`.chars().all(|c| ...)` 接收一个闭包谓词，采用短路逻辑检查字符串中的每一个字符。

use std::convert::{TryFrom, TryInto};

// -----------------------------------------------------------------------------
// 例 1：偶数结构体 (简单自定义错误类型)
// -----------------------------------------------------------------------------
#[derive(Debug, PartialEq)]
struct EvenNumber(i32);

// 自定义错误类型：为了让 assert_eq! 能够比较 Error 实例，也必须加上 PartialEq
#[derive(Debug, PartialEq)]
struct OddError;

impl TryFrom<i32> for EvenNumber {
    // 语法点：关联类型 (Associated Type)。必须指定 `TryFrom` 槽位中的 `Error` 具体是什么类型。
    type Error = OddError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value))
        } else {
            Err(OddError)
        }
    }
}

// -----------------------------------------------------------------------------
// 例 2：大写字符串结构体 (字符串错误信息 + 迭代器闭包实践)
// -----------------------------------------------------------------------------
#[derive(Debug, PartialEq)]
struct UpperString(String);

impl TryFrom<&str> for UpperString {
    // 这里将关联类型 Error 指定为 String，方便返回格式化的错误描述信息
    type Error = String;

    fn try_from(val: &str) -> Result<Self, Self::Error> {
        // .chars() 返回字符迭代器 Iterator<Item = char>
        // .all(|c| ...) 接收闭包谓词，检查是否所有字符均满足大写条件（短路求值）
        if val.chars().all(|c| c.is_ascii_uppercase()) {
            Ok(UpperString(val.to_string()))
        } else {
            Err(format!("{} contains non-uppercase letters", val))
        }
    }
}

fn main() {
    // -------------------------------------------------------------------------
    // 1. 直接调用 TryFrom::try_from
    // -------------------------------------------------------------------------
    assert_eq!(EvenNumber::try_from(8), Ok(EvenNumber(8)));
    assert_eq!(EvenNumber::try_from(5), Err(OddError));

    // -------------------------------------------------------------------------
    // 2. 利用自动生成的 TryInto (.try_into())
    // -------------------------------------------------------------------------
    // 编译器规则：必须为 result 显式标注类型 Result<EvenNumber, OddError>，
    // 否则编译器推导不出 try_into() 的目标类型。
    let result_ok: Result<EvenNumber, OddError> = 8i32.try_into();
    assert_eq!(result_ok, Ok(EvenNumber(8)));

    let result_err: Result<EvenNumber, OddError> = 5i32.try_into();
    assert_eq!(result_err, Err(OddError));

    // -------------------------------------------------------------------------
    // 3. UpperString 验证逻辑
    // -------------------------------------------------------------------------
    assert_eq!(
        UpperString::try_from("HELLO"),
        Ok(UpperString("HELLO".to_string()))
    );
    assert_eq!(
        UpperString::try_from("Hello"),
        Err("Hello contains non-uppercase letters".to_string())
    );

    let upper_result: Result<UpperString, String> = "WORLD".try_into();
    assert_eq!(upper_result, Ok(UpperString("WORLD".to_string())));

    let upper_result_err: Result<UpperString, String> = "World".try_into();
    assert_eq!(
        upper_result_err,
        Err("World contains non-uppercase letters".to_string())
    );

    println!("TryFrom / TryInto 所有断言通过！");
}