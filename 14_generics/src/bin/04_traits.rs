// src/bin/04_traits.rs

// 定义两个无法被 Copy 的不可复制类型 (Non-copyable types)
struct Empty;
struct Null;

// ----------------------------------------------------
// 1. 定义泛型 Trait `DoubleDrop<T>`
// ----------------------------------------------------
// 该 Trait 在泛型参数 `T` 上泛化。
// `double_drop` 方法同时获取调用者 `self` 和传入参数 `T` 的所有权，
// 并在函数作用域结束时一并释放它们。
trait DoubleDrop<T> {
    fn double_drop(self, rhs: T);
}

// ----------------------------------------------------
// 2. 为任意类型 `U` 实现泛型 Trait `DoubleDrop<T>`
// ----------------------------------------------------
// `impl<T, U>` 声明了两个泛型类型参数：
// `U` 是实现该 Trait 的调用者类型，`T` 是方法传入参数的类型。
impl<T, U> DoubleDrop<T> for U {
    // 该方法接管了 `self` 和 `rhs` 的所有权，方法体为空，
    // 出作用域后两者均被自动 Drop (析构)
    fn double_drop(self, _rhs: T) {
        // `self` 和 `_rhs` 在这里离开作用域并释放资源
    }
}

fn main() {
    let empty = Empty;
    let null = Null;

    // ----------------------------------------------------
    // 所有权转移与 Drop 验证
    // ----------------------------------------------------
    // `empty` 作为 `self`，`null` 作为参数 `T` 传入 `double_drop`
    // 执行后，`empty` 和 `null` 的所有权均被 Consume (消费/销毁)
    empty.double_drop(null);

    // 检查所有权状态：
    // 若取消下方的注释，Rust 编译器会提示 `use of moved value`:
    // println!("{:?}", empty); // Error: value used here after move!
    // println!("{:?}", null);  // Error: value used here after move!

    println!("14.4 Traits 泛型 Trait 精读验证通过！");
}