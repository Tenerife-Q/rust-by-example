// src/bin/08_where_clauses.rs

use std::fmt::Debug;

// 定义一个 Trait：具有将自身放入 Option 中打印的能力
trait PrintInOption {
    fn print_in_option(self);
}

// ----------------------------------------------------
// 1. 普通复杂约束 vs where 子句表达力对比 (注释说明)
// ----------------------------------------------------
// 传统 Inline 语法：当类型多且约束长时，函数签名非常拥挤
// impl<A: Debug + Clone, D: Display + Default> MyTrait<A, D> for MyType {}

// where 子句语法：将类型声明与约束清晰解耦
// impl<A, D> MyTrait<A, D> for MyType
// where
//     A: Debug + Clone,
//     D: Display + Default,
// {}

// ----------------------------------------------------
// 2. 使用 where 子句约束复合类型 `Option<T>`
// ----------------------------------------------------
// 这里我们想要表达的约束是：`Option<T>` 必须实现 `Debug` Trait。
// 这种对 `Option<T>`（而不是单独对 `T`）的约束无法直接写在 `impl<T:...>` 的尖括号内部，
// 必须使用 `where` 子句来指定。
impl<T> PrintInOption for T
where
    Option<T>: Debug,
{
    fn print_in_option(self) {
        // 因为 Option<T> 实现了 Debug，所以可以安全地使用 `{:?}` 进行打印
        println!("{:?}", Some(self));
    }
}

fn main() {
    let vec = vec![1, 2, 3];
    let str_slice = "Hello Rust";

    // ----------------------------------------------------
    // where 子句约束校验
    // ----------------------------------------------------

    // `Vec<i32>` 被放入 Option 中后，`Option<Vec<i32>>` 实现了 `Debug`
    vec.print_in_option();

    // `&str` 被放入 Option 中后，`Option<&str>` 同样实现了 `Debug`
    str_slice.print_in_option();

    println!("14.7 Where clauses Where 子句精读验证通过！");
}