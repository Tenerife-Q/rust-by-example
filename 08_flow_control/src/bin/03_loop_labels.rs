// ch08_flow_control/src/bin/03_loop_labels.rs
//! 8.2.1 Nesting and labels (嵌套与标签) 精读
//! 
//! 重点解析：
//! 1. 标签语法必须以单引号开头，如 `'label_name:`。
//! 2. break 'label 可以直接跳出外层循环，无需逐层解套。

#![allow(unreachable_code, unused_labels)] // 允许不可达代码与未使用的标签警告

fn main() {
    // 为外层循环指定标签 'outer
    'outer: loop { 
        println!("Entered the outer loop");

        // 为内层循环指定标签 'inner
        'inner: loop {
            println!("Entered the inner loop");

            // 如果使用普通的 break; 则只会跳出内层循环 'inner
            // break;

            // 显式指定跳出外层循环 'outer
            break 'outer;
        }

        println!("This point will never be reached");
    }

    println!("Exited the outer loop");

    // ----------------------------------------------------
    // 【动手实验 1】：利用标签完成矩阵搜索
    // 请补全下面的 todo!()，在找到目标值 7 时，直接跳出双层循环！
    // ----------------------------------------------------
    let matrix = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let target = 7;
    let mut found = false;

    // _matrix 类型 [[i32; 3]; 3]
    // _row 类型 &[i32; 3]
    // 'search 标签用于标记外层循环
    // for &val in _row 模式匹配解构
    // _row自动迭代产出行中元素引用&i32
    // &val把引用解构为i32值并bind到val变量上 因为i32实现了Copy trait 所以可以直接解构
    'search: for _row in &matrix {
        for &val in _row {
            if val == target {
                found = true;
                // todo!("在这里使用 break 配合标签跳出外层搜索！");
                break 'search;
            }
        }
    }

    assert!(found, "Should find target 7");
}