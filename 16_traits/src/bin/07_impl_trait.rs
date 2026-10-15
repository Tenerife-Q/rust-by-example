// src/bin/07_impl_trait.rs

use std::io::{self, BufRead, Cursor};
use std::iter;
use std::vec::IntoIter;

// ============================================================================
// 1. `impl Trait` 作为参数类型（Argument Position）的深度剖析
// ============================================================================

/// 解析 CSV 文档的函数。
/// 
/// 【语法对比与底层原理】：
/// - 签名中的 `src: impl std::io::BufRead` 是一个**语法糖**。
/// - 它完全等价于显式泛型写法：`fn parse_csv_document<R: std::io::BufRead>(src: R)`。
/// 
/// 【核心限制】：
/// 使用 `impl Trait` 作为参数类型时，调用者**无法**通过 Turbofish 语法（如 `parse_csv_document::<Cursor<&str>>(...)`）
/// 显式指定具体类型，必须完全交由编译器进行自动类型推导（Type Inference）。
fn parse_csv_document(src: impl std::io::BufRead) -> io::Result<Vec<Vec<String>>> {
    // src.lines()：按行读取数据，产出 Result<String, io::Error> 的迭代器
    src.lines()
        .map(|line_result| {
            // 对每一行的读取结果进行模式匹配/映射
            line_result.map(|line_content| {
                line_content
                    .split(',') // 1. 按逗号分割字符串
                    .map(|entry| String::from(entry.trim())) // 2. 去除前后空白并转为 String
                    .collect() // 3. 将单行所有字段收集为 Vec<String>
            })
        })
        .collect() // 将所有行收集为 Vec<Vec<String>>
}

// ============================================================================
// 2. `impl Trait` 作为返回类型（Return Position）—— 迭代器链简化
// ============================================================================

// 【反面教材：显式写出冗长的嵌套迭代器类型】
// 观察其显式的返回类型：嵌套了三层泛型，极难手动维护。
fn combine_vecs_explicit_return_type(
    v: Vec<i32>,
    u: Vec<i32>,
) -> iter::Cycle<iter::Chain<IntoIter<i32>, IntoIter<i32>>> {
    v.into_iter().chain(u.into_iter()).cycle()
}

// 【正面示范：使用 `impl Trait` 隐藏极其复杂的返回类型】
// 语义完全相同，但对外签名极度清爽。
// 编译器会在编译期进行单态化（Monomorphization），生成高效的内联机器码，零运行时开销。
fn combine_vecs(
    v: Vec<i32>,
    u: Vec<i32>,
) -> impl Iterator<Item = i32> {
    v.into_iter().chain(u.into_iter()).cycle()
}

// ============================================================================
// 3. 闭包（Closures）与未命名匿名类型的静态返回
// ============================================================================

/// 返回一个加法器闭包，接收一个 i32 并加上捕获的 y。
/// 
/// 【底层原理】：
/// - 每一个闭包在 Rust 中都有一个编译期生成的、独一无二的**匿名具体类型**。
/// - 在 `impl Trait` 诞生之前，返回闭包必须借助堆上的 `Box<dyn Fn>` 进行动态分发。
/// - 现在通过 `-> impl Fn(i32) -> i32`，我们完全可以在编译期静态返回它！
fn make_adder_function(y: i32) -> impl Fn(i32) -> i32 {
    // `move` 关键字强制将外部环境变量 y 的所有权移动进闭包内部，
    // 确保即使当前函数栈帧销毁，y 的生命周期依然安全。
    move |x: i32| x + y
}

// ============================================================================
// 4. 带有生命周期约束的复杂迭代器链（Filter 与 Map）
// ============================================================================

/// 接收一个 Vec 的不可变借用，过滤出正数并将其加倍后返回。
/// 
/// 【签名深度解析】：
/// - `numbers: &'a Vec<i32>`：输入参数带有显式生命周期 `'a`。
/// - `-> impl Iterator<Item = i32> + 'a`：返回一个迭代器，并且该迭代器受到生命周期 `'a` 的约束（Lifetime Bound），
///   因为迭代器内部持有了外部向量的借用切片，必须保证迭代器不能比数据活得久（防止悬垂指针）。
fn double_positives<'a>(numbers: &'a Vec<i32>) -> impl Iterator<Item = i32> + 'a {
    numbers
        .iter()                // 1. 产生产出 &i32 的借用迭代器
        .filter(|&&x| x > 0)   // 2. 过滤掉小于等于 0 的元素（双重引用解构匹配）
        .map(|&x| x * 2)       // 3. 将剩余元素解引用并乘以 2
}

// ============================================================================
// 5. 主函数：全方位验证
// ============================================================================

fn main() -> io::Result<()> {
    // ----------------------------------------------------
    // 验证 1：作为参数类型的 `parse_csv_document`
    // ----------------------------------------------------
    let csv_data = "apple, banana, cherry\n  dog, elephant,  fox \n";
    // Cursor 实现了 BufRead 特征，这里演示了将实现了 BufRead 的类型传入 `impl BufRead` 参数
    let cursor = Cursor::new(csv_data);
    
    let parsed_result = parse_csv_document(cursor)?;
    println!("Parsed CSV result: {:?}", parsed_result);
    assert_eq!(parsed_result.len(), 2);
    assert_eq!(parsed_result[0], vec!["apple", "banana", "cherry"]);
    assert_eq!(parsed_result[1], vec!["dog", "elephant", "fox"]);

    // ----------------------------------------------------
    // 验证 2：作为返回类型的 `combine_vecs` 无限循环迭代器
    // ----------------------------------------------------
    let v1 = vec![1, 2, 3];
    let v2 = vec![4, 5];
    let mut v3 = combine_vecs(v1, v2);

    assert_eq!(Some(1), v3.next());
    assert_eq!(Some(2), v3.next());
    assert_eq!(Some(3), v3.next());
    assert_eq!(Some(4), v3.next());
    assert_eq!(Some(5), v3.next());
    assert_eq!(Some(1), v3.next()); // .cycle() 触发循环，回到头部 1
    println!("combine_vecs validation passed successfully!");

    // ----------------------------------------------------
    // 验证 3：静态返回闭包 `make_adder_function`
    // ----------------------------------------------------
    let plus_one = make_adder_function(1);
    assert_eq!(plus_one(2), 3); // 2 + 1 = 3
    println!("make_adder_function validation passed successfully!");

    // ----------------------------------------------------
    // 验证 4：带有生命周期的过滤映射迭代器 `double_positives`
    // ----------------------------------------------------
    let singles = vec![-3, -2, 2, 3];
    let doubles = double_positives(&singles);
    
    // collect 将迭代器收集为 Vec<i32>：正数 2, 3 翻倍后应为 4, 6
    assert_eq!(doubles.collect::<Vec<i32>>(), vec![4, 6]);
    println!("double_positives validation passed successfully!");

    println!("All 16.7 impl Trait comprehensive test cases passed!");
    Ok(())
}