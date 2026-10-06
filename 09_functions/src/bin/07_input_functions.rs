// 9.3.4 Input functions 函数作为输入参数
// 深度剖析：普通函数与闭包在 Trait Bound 下的统一性，以及函数指针 (fn) 的自动实现

// ============================================================================
// 【核心理论机制】
//
// 1. 普通函数与闭包的统一性：
//    Rust 的函数（Function）默认自动实现了 `Fn`、`FnMut` 和 `FnOnce` Trait。
//    这意味着：只要一个高阶函数声明了 `F: Fn()` 类型的 Trait Bound 约束，
//    你既可以向它传递一个匿名闭包，也可以直接传递一个普通函数名作为参数！
//
// 2. 函数指针类型 `fn` vs 闭包 Trait `Fn`：
//    - `fn` (小写) 是一个具体类型，代表没有捕获环境的函数指针（占用 8 字节）。
//    - `Fn` (大写) 是一个 Trait，代表可调用的实体（可以是闭包，也可以是普通函数）。
//    - 任何不捕获外部环境的闭包，都可以隐式强转为 `fn` 函数指针。
// ============================================================================

// 定义一个接收泛型 F 参数的高阶函数，约束 F 必须实现 Fn() Trait
fn call_me<F: Fn()>(f: F) {
    f();
}

// 定义一个普通的 Rust 函数（非闭包）
fn regular_function() {
    println!("I'm a regular function!");
}

fn main() {
    // 1. 定义一个满足 Fn Bound 的匿名闭包
    let closure = || println!("I'm a closure!");

    // 2. 将闭包作为参数传递给 call_me
    println!("--- Calling with closure ---");
    call_me(closure);

    // 3. 将普通函数名作为参数直接传递给 call_me（完全满足 F: Fn() 约束！）
    println!("--- Calling with regular function ---");
    call_me(regular_function);

    // =========================================================================
    // 进阶补充：函数指针 fn 类型隐式转换
    // =========================================================================
    // 不捕获环境的闭包，可以显式转换为函数指针类型 `fn()`
    let non_capturing_closure: fn() = || println!("I'm a non-capturing closure converted to fn!");
    call_me(non_capturing_closure);
}