// ==============================================================================
// 专题特训：彻底攻克 map 与 and_then 的本质差异与使用场景
// 
// 【核心辨析】：
// 1. map(f): 闭包 f 返回的是【普通值 T】。系统负责把结果打包成 Option<T>。
// 2. and_then(f): 闭包 f 自身返回的就是【包装盒 Option<T>】。系统不再额外打包！
// ==============================================================================

/// 一个返回普通值的操作（绝不会失败）
fn square(x: u32) -> u32 {
    x * x
}

/// 一个本身就可能失败的操作（返回 Option 包装盒）
/// 只有当输入是偶数时才有意义，奇数直接失败返回 None
fn halve_if_even(x: u32) -> Option<u32> {
    if x % 2 == 0 {
        Some(x / 2)
    } else {
        None
    }
}

fn main() {
    println!("=== 1. map 的正确用法（闭包返回普通值） ===");
    let num = Some(4);
    // square 返回普通数字 u32，map 负责在外面套上 Some(...)
    let mapped: Option<u32> = num.map(square);
    println!("num.map(square) 结果: {:?}", mapped); // Some(16)

    println!("\n=== 2. 错误示范：如果对返回 Option 的函数强行使用 map ===");
    // halve_if_even 本身就返回 Option<u32>
    // 如果用 map，系统又在外面套了一层 Some，结果变成了双层套娃！
    let nested: Option<Option<u32>> = num.map(halve_if_even);
    println!("num.map(halve_if_even) 导致套娃: {:?}", nested); // Some(Some(2))
    println!("  -> 看到没！类型变成了 Option<Option<u32>>，你必须解包两次才能拿到 2！");

    println!("\n=== 3. 正确示范：使用 and_then 自动压平（扁平化） ===");
    // and_then 发现闭包返回了 Option，直接采纳该 Option，绝不再套第二层！
    let flattened: Option<u32> = num.and_then(halve_if_even);
    println!("num.and_then(halve_if_even) 清爽单层: {:?}", flattened); // Some(2)

    println!("\n=== 4. 验证短路特性 ===");
    let odd = Some(5);
    // 5 不是偶数，halve_if_even 返回 None，整个链条立刻优雅落地为 None
    let odd_result: Option<u32> = odd.and_then(halve_if_even);
    println!("奇数处理结果: {:?}", odd_result); // None

    println!("\n=== 5. 链式连续调用对比 ===");
    // 组合拳：先平方（普通变换用 map），再尝试折半（可能落空用 and_then）
    let result = Some(6)
        .map(|x| x + 4)            // 6 + 4 = 10，普通运算用 map -> Some(10)
        .and_then(halve_if_even)   // 10 / 2 = 5，可能失败用 and_then -> Some(5)
        .map(square);              // 5 * 5 = 25，普通运算用 map -> Some(25)

    println!("链式流水线最终结果: {:?}", result); // Some(25)
}