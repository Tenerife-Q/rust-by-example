// 9.3.5 As output parameters 闭包与函数作为返回值
// 深度剖析：impl Trait 语法、Fn / FnMut / FnOnce 作为返回值的区别，以及 move 的必要性

// ============================================================================
// 【核心理论机制】
//
// 1. 返回闭包为什么必须用 impl Trait？
//    每一个闭包都有独特的匿名结构体类型，开发者无法在代码中显式写出其具体名称。
//    `impl Trait` 允许我们向编译器表达：“此函数会返回一个实现了该 Trait 的具体类型”。
//
// 2. 为什么必须使用 `move` 关键字？
//    函数返回时，其局部变量栈帧将被清理。
//    如果不加 move，闭包会尝试建立对局部变量的引用 (&T / &mut T)，这会导致悬垂指针。
//    加上 move 强行将变量所有权转移（Move/Copy）进闭包结构体中，保证返回后的内存安全。
// ============================================================================

// 1. 返回实现了 Fn 的闭包 (仅读取环境)
fn create_fn() -> impl Fn() {
    let text = "Fn".to_owned();

    // 必须使用 move，将 text 的所有权移入闭包内部
    move || println!("This is a: {}", text)
}

// 2. 返回实现了 FnMut 的闭包 (修改环境)
fn create_fnmut() -> impl FnMut() {
    let mut text = "FnMut".to_owned();

    // 必须使用 move，并在闭包内对 text 进行修改
    move || {
        text.push_str(" (modified)");
        println!("This is a: {}", text);
    }
}

// 3. 返回实现了 FnOnce 的闭包 (消耗环境)
fn create_fnonce() -> impl FnOnce() {
    let text = "FnOnce".to_owned();

    // 必须使用 move，闭包内部消耗了 text 的所有权 (std::mem::drop)
    move || {
        println!("This is a: {}", text);
        std::mem::drop(text); // 显式消耗所有权，导致该闭包只能被调用一次！
    }
}

fn main() {
    // 获取返回的各种闭包实例
    let fn_plain = create_fn();
    let mut fn_mut = create_fnmut();
    let fn_once = create_fnonce();

    // 1. 调用 Fn 闭包 (可以多次调用)
    fn_plain();
    fn_plain();

    // 2. 调用 FnMut 闭包 (可以多次调用，但需要闭包变量本身是 mut)
    fn_mut();
    fn_mut();

    // 3. 调用 FnOnce 闭包 (只能调用一次，调用后该闭包被消耗)
    fn_once();

    // 如果取消下行注释，编译会直接报错：use of moved value: `fn_once`
    // fn_once();
}