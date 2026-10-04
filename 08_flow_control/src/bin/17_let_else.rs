// ch08_flow_control/src/bin/17_let_else.rs
//! 8.7 let-else 精读 (Rust 1.65+ 现代控制流)

use std::str::FromStr;

/// 示例函数：解析类似于 "3 chairs" 的字符串，返回元组 (3, "chairs")
fn get_count_item(s: &str) -> (u64, &str) {
    let mut it = s.split(' ');

    // 使用 let-else 解构：若匹配成功，count_str 和 item 直接在函数后续代码中可用！
    // 若匹配失败（例如缺少空格），执行 else 块中的 panic! 发散代码
    let (Some(count_str), Some(item)) = (it.next(), it.next()) else {
        panic!("Can't segment count item pair: '{s}'");
    };

    // 解析数字：若解析失败，立刻 panic! 提前返回
    let Ok(count) = u64::from_str(count_str) else {
        panic!("Can't parse integer: '{count_str}'");
    };

    // 注意：count 和 item 的作用域延伸到了这里！完全没有嵌套缩进！
    (count, item)
}

fn main() {
    let (count, item) = get_count_item("3 chairs");
    assert_eq!(count, 3);
    assert_eq!(item, "chairs");
    println!("Parsed successfully: count = {}, item = {}", count, item);

    // ----------------------------------------------------
    // 【动手实验】：体验 let-else 在循环和选项提取中的强大之处
    // 请补全 todo!()：提取 value，若为 None 则跳过当前循环 (continue)
    // ----------------------------------------------------
    let items = vec![Some(10), None, Some(20), None, Some(30)];
    let mut sum = 0;

    for item in items {
        let Some(val) = item else {
            // todo!("匹配失败时，使用 continue 跳过本轮");
            continue;
        };
        sum += val;
    }

    println!("Sum of Somes: {}", sum);
}