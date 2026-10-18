// ==============================================================================
// 章节：18.5.2 Defining an error type (对应 PDF Page 28-29)
// 
// 【核心机制精读总结】：
// 1. 为什么需要统一自定义错误？
//    上层业务通常不关心底层具体是“空指针”还是“正则解析失败”，
//    上层只希望得到统一的领域错误类型（Domain Error）。
// 
// 2. 自定义错误设计黄金法则 (PDF Page 28)：
//    - 用同一个类型统摄不同的失败根源；
//    - 必须为用户呈现友好、可读的错误提示（实现 fmt::Display）；
//    - 易于与其他错误比对、克隆或传递；
//    - 适度携带上下文（不要用纯裸 String，否则难以做模式匹配）。
// 
// 3. 桥接技术点：
//    - vec.first().ok_or(DoubleError): 将 Option 转换成 Result，遇 None 转为 DoubleError；
//    - parse().map_err(|_| DoubleError): 将 ParseIntError 抹平并转换成 DoubleError。
// ==============================================================================

use std::fmt;

// 定义专属于本业务的自定义错误类型
#[derive(Debug, Clone, PartialEq)]
struct DoubleError;

// 规约 1：错误必须面向终端用户提供友好的展示信息，因而必须实现 Display 特征
impl fmt::Display for DoubleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid first item to double (无法完成首元素翻倍操作)")
    }
}

// 统一的模块别名
type Result<T> = std::result::Result<T, DoubleError>;

/// 彻底消除了不同错误类型的隔阂，统一向外产出 Result<i32, DoubleError>
fn double_first(vec: Vec<&str>) -> Result<i32> {
    vec.first()
        // 关键点 1: ok_or 将 None 转换成自定义的 DoubleError 错误
        .ok_or(DoubleError)
        .and_then(|s| {
            s.parse::<i32>()
                // 关键点 2: map_err 将底层的 ParseIntError 映射收敛为统一的 DoubleError
                .map_err(|_| DoubleError)
                .map(|i| 2 * i)
        })
}

/// 打印统一结果的辅助函数
fn print_summary(result: Result<i32>) {
    match result {
        Ok(n) => println!("  -> [成功] 最终结果为: {}", n),
        // 此处打印利用了 Display 特征，展示友好提示
        Err(e) => println!("  -> [失败] 统一捕获领域错误: {}", e),
    }
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 测试统一错误类型的处理 ===");
    print_summary(double_first(numbers));
    print_summary(double_first(empty));
    print_summary(double_first(strings));

    println!("\n=== 15_custom_error_type 运行完毕 ===");
}