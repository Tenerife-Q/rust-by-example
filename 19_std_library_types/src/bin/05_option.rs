// ch19_std_library_types/src/bin/05_option.rs

// ==========================================
// 1. 安全计算：用 Option 替代 panic
// ==========================================
// 一个不会触发崩溃（panic）的整数除法函数
// 【类型签名解读】：
// 返回值不是裸的 i32，而是 Option<i32>。
// 这从 API 层面清晰告知调用方：计算有可能无意义/失败，你必须显式处理！
fn checked_division(dividend: i32, divisor: i32) -> Option<i32> {
    if divisor == 0 {
        // 失败或无意义的结果用 None 变体表示
        None
    } else {
        // 计算成功的有效结果用 Some 变体包裹并返回
        Some(dividend / divisor)
    }
}

// ==========================================
// 2. 模式匹配消费 Option
// ==========================================
// 此函数处理可能失败的除法操作
fn try_division(dividend: i32, divisor: i32) {
    // 【底层慢动作解密：模式匹配 match】
    // Option 值是枚举类型，可以通过 match 穷尽拆包。
    // 编译器会强制检查：必须同时列出 None 和 Some 两个分支，缺一不可！
    match checked_division(dividend, divisor) {
        None => println!("{} / {} failed!", dividend, divisor),
        Some(quotient) => {
            println!("{} / {} = {}", dividend, divisor, quotient)
        },
    }
}

fn main() {
    try_division(4, 2);
    try_division(1, 0);

    // ==========================================
    // 3. None 变量的类型绑定与推导
    // ==========================================
    // 将 `None` 绑定给变量时，因为没有有效载荷，编译器无法推导 T 的类型，必须显式标注：
    let none: Option<i32> = None;
    
    // 【语法糖点拨】：双冒号加尖括号（Turbofish 涡轮双鱼语法 `::<Type>`）
    // 下面这种写法与上面的显式类型注解完全等价
    let _equivalent_none = None::<i32>;

    // 编译器可以根据实参 `0f32` 自动推导 optional_float 为 Option<f32>
    let optional_float = Some(0f32);

    // ==========================================
    // 4. 解包机制：.unwrap() 的两面性
    // ==========================================
    // 【成功解包】：
    // 当内部是 Some(value) 时，unwrap() 会消耗或拷贝出内部的值并返回
    println!("{:?} unwraps to {:?}", optional_float, optional_float.unwrap());

    // 【致命陷阱演示】：
    // 对包含 None 的变量调用 `.unwrap()` 会立刻引发 panic 并退出当前线程！
    // 官方示例保留这行是为了让学习者亲身体会 panic 的行为。
    // 在生产环境中，应该使用 `match`、`if let` 或者 `.unwrap_or(0)` 来替代。
    println!("{:?} unwraps to {:?}", none, none.unwrap());
}