// ============================================================================
// 《Rust by Example》第 17.5 节：DRY (Don't Repeat Yourself)
// 文件位置: ch17_macros/src/bin/05_dry.rs
// 运行命令: cargo run -p ch17_macros --bin 05_dry
// ============================================================================

use std::ops::{Add, Mul, Sub};

/// 定义一个用于检查两个向量长度是否一致的宏
macro_rules! assert_equal_len {
    // `$op:tt` 指示符用来接收运算符或记号
    ($a:expr,$b:expr, $func:ident,$op:tt) => {
        assert!(
            $a.len() ==$b.len(),
            "{:?}: dimension mismatch: {:?} {:?} {:?}",
            stringify!($func),
            ($a.len(),),
            stringify!($op),
            ($b.len(),)
        );
    };
}

/// 定义一个用于批量生成复合赋值运算函数的宏
macro_rules! op {
    ($func:ident,$bound:ident, $op:tt,$method:ident) => {
        // 生成对应名称的函数，并约束泛型 T 满足指定的特征
        fn $func<T:$bound<T, Output = T> + Copy>(xs: &mut Vec<T>, ys: &Vec<T>) {
            // 在函数内部调用另一个宏来检查长度
            assert_equal_len!(xs, ys, $func,$op);

            for (x, y) in xs.iter_mut().zip(ys.iter()) {
                // 利用特征的方法进行计算并赋回原位
                *x = $bound::$method(*x, *y);
            }
        }
    };
}

// 利用 `op!` 宏快速实现 add_assign、mul_assign 和 sub_assign 函数
op!(add_assign, Add, +, add);
op!(mul_assign, Mul, *=, mul);
op!(sub_assign, Sub, -, sub);

fn main() {
    let mut xs = vec![1u32, 2u32, 3u32];
    let ys = vec![2u32, 3u32, 4u32];

    println!("Before add_assign: {:?}", xs);
    add_assign(&mut xs, &ys);
    println!("After add_assign:  {:?}", xs);

    let mut mul_xs = vec![2u32, 3u32, 4u32];
    let mul_ys = vec![3u32, 3u32, 3u32]; 
    mul_assign(&mut mul_xs, &mul_ys);
    println!("After mul_assign:  {:?}", mul_xs);

    let mut sub_xs = vec![3u32, 4u32, 5u32];
    let sub_ys = vec![1u32, 2u32, 1u32];
    sub_assign(&mut sub_xs, &sub_ys);
    println!("After sub_assign:  {:?}", sub_xs);
}