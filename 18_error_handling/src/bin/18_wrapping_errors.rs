// ==============================================================================
// 章节：18.5.5 Wrapping errors (对应 PDF Page 34-36)
// 
// 【核心机制精读总结】：
// 1. 为什么不用 Box<dyn Error> 而要包装（Wrapping）？
//    Box<dyn Error> 擦除了静态类型，调用者无法用 match 针对特定错误（如空切片）重试。
//    工业级标准做法是：用一个专门的 enum 将所有可能的底层错误包裹起来！
// 
// 2. 错误因果链 (Error Chaining / `source()` 方法):
//    std::error::Error 提供了可选虚方法 `source(&self) -> Option<&(dyn Error + 'static)>`。
//    通过重写 source()，我们可以像侦探一样，逐层追溯错误的根本原因（Caused by: ...）。
// 
// 3. 自动适配 From 特征：
//    为外层 enum 实现 `From<ParseIntError>`，让外部代码在调用 parse 时依然可以直接打 `?`，
//    编译器会自动把 ParseIntError 包裹进 DoubleError::Parse(err) 中！
// ==============================================================================

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// 定义专属于本模块的业务错误枚举，统摄所有可能的分支
#[derive(Debug)]
enum DoubleError {
    EmptyVec,
    // 将底层库的 ParseIntError 作为负载完整包裹保留下来！
    Parse(ParseIntError),
}

// 契约 1: 实现 Display，呈现业务级别的可读描述
impl fmt::Display for DoubleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            DoubleError::EmptyVec => write!(f, "please use a vector with at least one element"),
            DoubleError::Parse(..) => write!(f, "the provided string could not be parsed as int"),
        }
    }
}

// 契约 2: 实现 std::error::Error，关键是重写 source() 追溯因果链
impl Error for DoubleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match *self {
            DoubleError::EmptyVec => None, // 自身就是根因，没有更深层的底层错误
            // 将内部包含的 ParseIntError 暴露给外部诊断器，形成因果链！
            DoubleError::Parse(ref e) => Some(e),
        }
    }
}

// 契约 3: 实现 From<ParseIntError>，打通 ? 操作符的自动类型转换
impl From<ParseIntError> for DoubleError {
    fn from(err: ParseIntError) -> DoubleError {
        DoubleError::Parse(err)
    }
}

type Result<T> = std::result::Result<T, DoubleError>;

/// 极度干净清爽的业务核心逻辑
fn double_first(vec: Vec<&str>) -> Result<i32> {
    // 缺失转化为明确的枚举变体
    let first = vec.first().ok_or(DoubleError::EmptyVec)?;
    // parse 遇到错误时，因实现了 From<ParseIntError>，`?` 自动将其转为 DoubleError::Parse
    let parsed = first.parse::<i32>()?;

    Ok(2 * parsed)
}

/// 打印函数：不仅打印当前错误，更递归追踪 source() 因果链
fn print_diagnostic(result: Result<i32>) {
    match result {
        Ok(n) => println!("  -> [业务成功]: {}", n),
        Err(e) => {
            println!("  -> [顶层业务错误]: {}", e);
            // 深入追溯：利用 source() 检查是否存在深层嵌套诱因
            if let Some(source) = e.source() {
                println!("     └── 根本诱因 (Caused by): {}", source);
            }
        }
    }
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 测试工业级枚举包装与因果链追踪 ===");
    print_diagnostic(double_first(numbers));
    print_diagnostic(double_first(empty));
    print_diagnostic(double_first(strings));

    println!("\n=== 18_wrapping_errors 运行完毕 ===");
}