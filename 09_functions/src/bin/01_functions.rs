// 9.1 Functions 函数基础
// 对应 Rust by Example 9.1 官方示例及扩展调试

fn main() {
    // Rust 允许在函数定义之前直接调用函数（无声明顺序限制）
    fizzbuzz_to(100);
}

// 判断 lhs 是否能被 rhs 整除
// 返回值类型为 bool，带有明确的类型标注 -> bool
fn is_divisible_by(lhs: u32, rhs: u32) -> bool {
    // 边界条件处理：如果除数为 0，提早返回（Early Return）
    if rhs == 0 {
        return false;
    }

    // 最后一个表达式的值作为返回值，无需 return 关键字，末尾切勿加分号
    lhs % rhs == 0
}

// 不返回有用值的函数，其底层隐式返回单元类型 ()
// 这里的 `-> ()` 在语法上是显式写的，但通常可以省去
fn fizzbuzz(n: u32) -> () {
    if is_divisible_by(n, 15) {
        println!("fizzbuzz");
    } else if is_divisible_by(n, 3) {
        println!("fizz");
    } else if is_divisible_by(n, 5) {
        println!("buzz");
    } else {
        println!("{}", n);
    }
}

// 当函数返回 `()` 时，函数签名中的返回类型 `-> ()` 可以直接省略
fn fizzbuzz_to(n: u32) {
    for n in 1..=n {
        fizzbuzz(n);
    }
}