// 文件位置: ch04_variable_bindings/src/bin/04_declare_first.rs
// 调试命令: cargo run -p ch04_variable_bindings --bin 04_declare_first

fn main() {
    // -----------------------------------------------------------------
    // 1. 先声明，后续在相同/内部作用域初始化
    // -----------------------------------------------------------------
    // 声明一个变量绑定，此时内存中未写入有效值，类型为 i32
    let a_binding: i32;

    {
        let x = 2;
        // 正确：对外部作用域声明的变量进行第一次赋值（初始化）
        a_binding = x * x;
    }

    // 此时 a_binding 已经被成功初始化，可以安全读取
    println!("a binding: {}", a_binding);

    // -----------------------------------------------------------------
    // 2. 故意触发“使用未初始化变量”编译器报错 (已注释，供实验)
    // -----------------------------------------------------------------
    let another_binding: i32;

    // 尝试在赋值前直接读取（解开下一行注释将直接导致编译失败 [E0381]）
    // println!("another binding: {}", another_binding); // Error! Use of uninitialized binding

    // 重新正确赋值初始化
    another_binding = 1;
    println!("another binding: {}", another_binding);

    // -----------------------------------------------------------------
    // 3. 常见实用场景：条件分支下的延迟初始化
    // -----------------------------------------------------------------
    let condition = true;
    let computed_value: &str; // 延迟初始化

    if condition {
        computed_value = "Success";
    } else {
        computed_value = "Failed";
    }

    // 所有分支均覆盖了初始化，编译器完全放行
    println!("Computed status: {}", computed_value);





    // let val: i32;
    // let flag = true;

    // if flag {
    //     val = 100;
    // }
    // // 注意：没有 else 分支！

    // println!("val is: {}", val);
    
    /*
    Rust 的静态分析是基于类型和分支结构的，而不是基于运行时的变量值推断（除非是 compile-time const）。
    只要控制流图里存在未初始化的路径（如隐藏的“不满足 if 条件”路径），编译器就判定为不安全。

error[E0381]: used binding `val` is possibly-uninitialized
  --> 04_variable_bindings/src/bin/04_declare_first.rs:55:28
   |
47 |     let val: i32;
   |         --- binding declared here but left uninitialized
...
50 |     if flag {
   |        ---- if this `if` condition is `false`, `val` is not initialized
51 |         val = 100;
52 |     }
   |      - an `else` arm might be missing here, initializing `val`
...
55 |     println!("val is: {}", val);
   |                            ^^^ `val` used here but it is possibly-uninitialized
   |
   = note: when checking initialization, the compiler describes possible control-flow paths without evaluating whether branch conditions can actually have the values shown

For more information about this error, try `rustc --explain E0381`.
error: could not compile `ch04_variable_bindings` (bin "04_declare_first") due to 1 previous error
tenerife@TenerifedeMacBook-Pro rust-by-example % 


读取未初始化的变量会导致编译错误，因为 Rust 的静态分析会检测到潜在的控制流路径，使得变量在某些情况下可能未被初始化。
Rust允许先变量绑定再赋值初始化，但是在所有可能的控制流路径中，变量必须在使用前被初始化，否则编译器会报错。
所以尽量直接使用的地方直接声明并初始化变量，避免先声明后赋值带来的潜在未初始化风险。
    */
}