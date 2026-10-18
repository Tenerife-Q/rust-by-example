// ==============================================================================
// 章节：18.5.4 Other uses of ? (对应 PDF Page 32-33)
// 
// 【核心机制精读总结】：
// 1. ? 操作符隐藏的第二重魔法：
//    在 12 节我们提到 ? 是 early return 的缩写，但它真正的完整脱糖公式是：
//    let val = match expr {
//        Ok(t) => t,
//        Err(err) => return Err(From::from(err)), // 注意这里的 From::from！
//    };
// 
// 2. 自动类型转换：
//    只要源错误类型 E_src 能够通过 From 特征转化为目标返回类型的 E_target，
//    `?` 操作符就会在背后默默执行转换！
// 
// 3. 威力：
//    因为 Box<dyn Error> 实现了对所有 Error 的 From 转换，
//    所以 16 节中恶心的 `.ok_or_else(|| ...into())` 和 `.map_err(From::from)`
//    全部可以直接删掉，直接平铺写 `?` 即可自动装箱！
// ==============================================================================

use std::error;
use std::fmt;

type Result<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug)]
struct EmptyVec;

impl fmt::Display for EmptyVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid first item to double (切片中无任何元素)")
    }
}

impl error::Error for EmptyVec {}

/// 现代终极平铺写法：彻底告别 combinators 嵌套和手动的 From::from
fn double_first(vec: Vec<&str>) -> Result<i32> {
    // 1. ok_or(EmptyVec) 产生 Result<&str, EmptyVec>
    //    由于 EmptyVec 实现了 Error，`?` 自动调用 From::from 将其装箱为 Box<dyn Error> 并提前返回！
    let first = vec.first().ok_or(EmptyVec)?;

    // 2. parse::<i32>() 产生 Result<i32, ParseIntError>
    //    `?` 再次自动调用 From::from 将 ParseIntError 装箱为 Box<dyn Error> 并提前返回！
    let parsed = first.parse::<i32>()?;

    Ok(2 * parsed)
}

fn print_result(result: Result<i32>) {
    match result {
        Ok(n) => println!("  -> [平铺成功]: {}", n),
        Err(e) => println!("  -> [? 自动装箱捕获]: {}", e),
    }
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];

    println!("=== 1. 验证借助 ? 与 From 自动装箱的威力 ===");
    print_result(double_first(numbers));
    print_result(double_first(empty));
    print_result(double_first(strings));

    println!("\n=== 17_question_mark_from 运行完毕 ===");
}