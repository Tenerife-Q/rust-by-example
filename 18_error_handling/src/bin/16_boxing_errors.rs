// ==============================================================================
// 章节：18.5.3 Boxing errors (对应 PDF Page 30-31)
// 
// 【核心机制精读总结】：
// 1. 为什么需要 Boxing (装箱)？
//    在 15 节中，我们为每一个业务手写专用结构体并逐个 map_err，非常繁重。
//    若我们不在乎编译期确切知道是哪种具体错误，只要求“它是一个错误”，
//    就可以使用动态分发（Dynamic Dispatch）特征对象：Box<dyn std::error::Error>。
// 
// 2. std::error::Error 特征：
//    这是 Rust 标准库所有错误的母体特征。它要求类型必须同时满足 Debug + Display。
//    标准库为 Box<dyn Error> 实现了万能转换：
//    impl<E: Error> From<E> for Box<dyn Error>
//    因此任何实现了 Error 特征的类型，都可以通过 .into() 极速装箱！
// 
// 3. 代价与妥协：
//    - 收益：消除了具体类型的隔阂，任何实现了 Error 的对象都能塞进同一个 Result；
//    - 代价：具体类型在编译期被擦除（Type Erasure），运行时需要走虚表（vtable）查找。
// ==============================================================================

use std::error;
use std::fmt;

// 使用类型别名：错误类型直接抹平为特征对象堆指针 Box<dyn error::Error>
type Result<T> = std::result::Result<T, Box<dyn error::Error>>;

// 定义一个代表“空切片”的微型错误类型
#[derive(Debug, Clone)]
struct EmptyVec;

// 规约 1：必须实现 Display
impl fmt::Display for EmptyVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid first item to double (切片中无任何元素)")
    }
}

// 规约 2：实现 std::error::Error 特征（全部方法均有默认实现，写空块即可）
impl error::Error for EmptyVec {}

fn double_first(vec: Vec<&str>) -> Result<i32> {
    vec.first()
        // 步骤 1：利用 ok_or_else 惰性触发，并用 .into() 将 EmptyVec 自动装箱入堆
        .ok_or_else(|| EmptyVec.into())
        .and_then(|s| {
            s.parse::<i32>()
                // 步骤 2：利用 From::from 将标准库的 ParseIntError 同样装箱为 Box<dyn Error>
                .map_err(From::from)
                .map(|i| 2 * i)
        })
}

fn print_result(result: Result<i32>) {
    match result {
        Ok(n) => println!("  -> [成功]: {}", n),
        // 此处的 e 是一个指向堆上具体错误类型的胖指针（Trait Object）
        Err(e) => println!("  -> [捕获装箱错误]: {}", e),
    }
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 测试 Box<dyn Error> 装箱错误处理 ===");
    print_result(double_first(numbers));
    print_result(double_first(empty));
    print_result(double_first(strings));

    println!("\n=== 16_boxing_errors 运行完毕 ===");
}