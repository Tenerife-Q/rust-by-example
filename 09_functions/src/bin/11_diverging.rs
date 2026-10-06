// 9.5 Diverging functions 发散函数 (!)
// 深度剖析：Never Type (!)、发散函数的特征、与 Unit () 的区别，以及 match 分支类型兼容

// 1. 显式标记返回类型为 ! 的发散函数 (必定触发 panic 或中断)
fn foo() -> ! {
    panic!("This call never returns!");
}

// 2. 经典工程应用：计算奇数之和，演示 continue (类型为 !) 在 match 中的类型兼容
fn sum_odd_numbers(up_to: u32) -> u32 {
    let mut acc = 0;
    for i in 0..up_to {
        // match 表达式要求所有分支返回相同的具体类型 (此处要求 u32)。
        // 奇数分支返回 u32 (i)；偶数分支返回 continue (类型为 !)。
        // 因为 ! 可以隐式转换为任意类型，所以整个 match 能够完美通过类型检查！
        let addition: u32 = match i % 2 == 1 {
            true => i,
            false => continue, // continue 的类型是 !
        };

        acc += addition;
    }
    acc
}

fn main() {
    // =========================================================================
    // 1. 验证发散表达式在 match 中的百搭类型转换
    // =========================================================================
    let sum = sum_odd_numbers(9);
    println!("Sum of odd numbers up to 9 (excluding): {}", sum);
    assert_eq!(sum, 16); // 1 + 3 + 5 + 7 = 16

    // =========================================================================
    // 2. 演示 () 与 ! 的区别
    // =========================================================================
    let unit_val: () = println!("This function returns unit () type.");
    println!("Unit value holds no information: {:?}", unit_val);

    // 如果取消下行注释，程序会在运行到此时打印 panic 并退出，永远不会执行后面的代码：
    // foo();
}