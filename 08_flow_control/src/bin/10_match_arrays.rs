// ch08_flow_control/src/bin/10_match_arrays.rs
//! 8.5.2 Destructuring Arrays and Slices (数组与切片解构) 精读

fn main() {
    let array = [3, -2, 6];
    // 变量绑定和类型约束
    /*
    下面match匹配格式 第1个和后面四个
    [] => { println!(); } 与 [] => println!(), 的区别：
        在 Rust 的 match 分支（Arm）中，这两者在功能和求值结果上完全相同，区别仅在于语法形式：

            带花括号块 { ... } 的分支：
                当某个分支内有多行代码需要执行时，必须使用 {} 包裹成一个块表达式（Block Expression）。
                块的最后一行若带分号，整个块的返回值就是单位类型 ()。
                花括号后面的逗号 , 是可选的（通常可以省略）。

            单条表达式 => expression, 的分支：
                当分支内只有一行表达式（如单个 println!() 宏或简单的计算）时，可以省略 {}。
                省略 {} 时，分支末尾必须加上逗号 ,（除非它是 match 的最后一个分支）。
            
        在 Rust 代码规范中，如果分支只有一行打印或简单返回，建议直接写 => println!(...),；
        如果包含多行逻辑，则使用 => { ... }。
    */
    match array {
        // 1. 精确匹配固定长度数组：解构第 2 和第 3 个元素
        [0, second, third] => {
            println!("array[0] = 0, array[1] = {}, array[2] = {}", second, third);
        }

        // 2. 使用 _ 忽略单个位置的值
        [1, _, third] => println!(
            "array[0] = 1, array[2] = {} and array[1] was ignored",
            third
        ),

        // 3. 结合 .. 忽略剩余元素
        [-1, second, ..] => println!(
            "array[0] = -1, array[1] = {} and all the other ones were ignored",
            second
        ),

        // 4. 使用 @ 结合 .. 将剩余的切片/数组子集绑定给 tail 变量
        [3, second, tail @ ..] => println!(
            "array[0] = 3, array[1] = {} and the other elements were {:?}",
            second, tail
        ),

        // 5. 组合模式：同时提取首元素、末尾元素，并把中间部分绑定到 middle
        [first, middle @ .., last] => println!(
            "array[0] = {}, middle = {:?}, array[2] = {}",
            first, middle, last
        ),
    }

    // ----------------------------------------------------
    // 【动手实验】：切片解构与模式匹配
    // 请补全 todo!()：匹配 slice 中的前两个元素，若分别为 10 和 20，则打印剩余元素的切片！
    // ----------------------------------------------------
    let slice: &[i32] = &[10, 20, 30, 40, 50];

    match slice {
        [10, 20, rest @ ..] => println!("Matched header 10, 20! Rest slice: {:?}", rest),
        _ => println!("No match!"),
    }
}