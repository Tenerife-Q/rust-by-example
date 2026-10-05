// 9.3 Closures 闭包基础
// 对应 Rust by Example 9.3 官方示例及类型推导锁定机制剖析

fn main() {
    let outer_var = 42;

    // 1. 普通函数无法直接捕获外部环境中的变量
    // 取消下面注释会导致编译器报错：can't capture dynamic environment in a fn item
    // fn function(i: i32) -> i32 { i + outer_var }

    // 2. 闭包的声明：显式类型标注 vs 类型自动推导
    // 显式类型标注闭包（语法与普通函数类似，但用 || 代替 ()）
    let closure_annotated = |i: i32| -> i32 { i + outer_var };

    // 自动类型推导闭包（最常用的简洁形式）
    let closure_inferred = |i| i + outer_var;

    // 调用闭包
    println!("closure_annotated: {}", closure_annotated(1));
    println!("closure_inferred: {}", closure_inferred(1));

    // 3. 闭包类型单态化与推导锁定
    // 第一次调用 closure_inferred(1) 时，编译器将 i 推导为 i32。
    // 该闭包类型的输入参数类型已被固定，不能再传入非 i32 类型的值。
    // 取消下面注释会导致编译器报错：mismatched types
    // println!("cannot reuse closure_inferred with another type: {}", closure_inferred(42.0));

    // 4. 无参数闭包
    let one = || 1;
    println!("closure returning one: {}", one());
}