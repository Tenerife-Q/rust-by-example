// ch08_flow_control/src/bin/12_match_pointers.rs
//! 8.5.4 Destructuring Pointers/Ref (指针与引用解构) 精读
//! 
//! 重点解析：
//! 1. * 是解引用操作（Dereferencing）：手动剥离引用，获取里面的值。
//! 2. & / ref / ref mut 是模式解构中的引用绑定（Destructuring）：
//!    - 在左侧模式中使用 &val：要求被匹配的值本身是引用，剥离 & 后绑定 val。
//!    - 在左侧模式中使用 ref / ref mut：被匹配的值不是引用，在匹配时为变量创建引用。

fn main() {
    // ----------------------------------------------------
    // 方式 1：匹配引用类型 (&i32) - 使用 & 解构
    // ----------------------------------------------------
    let reference = &42;

    match reference {
        // reference 的类型是 &i32
        // 左侧模式是 &val，两边的 & 抵消，val 被绑定为 i32 类型的值
        &val => println!("Got a value via destructuring: {:?}", val),
    }

    // ----------------------------------------------------
    // 方式 2：匹配引用类型 (&i32) - 先解引用 * 后匹配
    // ----------------------------------------------------
    match *reference {
        // *reference 将 &i32 解引用为 i32 值，直接绑定到 val
        val => println!("Got a value via dereferencing: {:?}", val),
    }

    // ----------------------------------------------------
    // 方式 3：匹配普通值 (i32) - 使用 ref 创建不可变引用
    // ----------------------------------------------------
    let value = 5;

    match value {
        // value 本身是普通的 i32（非引用）
        // 使用 ref r 关键字，使得 r 被绑定为 &i32（引用类型），而不移动 value 的所有权
        ref r => println!("Got a reference to a value: {:?}", r),
    }

    // ----------------------------------------------------
    // 方式 4：匹配可变普通值 (i32) - 使用 ref mut 修改值
    // ----------------------------------------------------
    let mut mut_value = 6;

    match mut_value {
        // ref mut m 使得 m 成为 &mut i32（可变引用）
        ref mut m => {
            // 要修改指针指向的内容，必须先用 * 解引用
            *m += 10;
            println!("We added 10. `mut_value`: {:?}", m);
        }
    }

    // 验证 mut_value 确实在 match 内部被修改了
    println!("mut_value after match: {}", mut_value);
}