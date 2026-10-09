// 13.4 自定义 cfg 条件属性 (Custom Conditionals)
// 本例展示如何使用自定义条件名称控制编译。

// 该函数仅在设置了名为 `some_condition` 的 cfg 标志时才会被编译
#[cfg(some_condition)]
fn conditional_function() {
    println!("condition met!");
}

fn main() {
    // 注意：如果在没有开启 `some_condition` 的情况下直接调用 conditional_function()，
    // 由于该函数根本不会被编译进 AST，此处会直接报 `E0425: cannot find function` 找不到函数的错误。
    // 因此调用处也必须用条件编译包裹，或者仅在条件满足时使用。
    #[cfg(some_condition)] 
    // 如果上面这里注释掉，编译器会报错：cannot find function `conditional_function` in this scope
    conditional_function();

    println!("Program finished.");
}