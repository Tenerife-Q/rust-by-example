// 文件位置: ch04_variable_bindings/src/bin/02_mutability.rs
// 调试命令: cargo run -p ch04_variable_bindings --bin 02_mutability

fn main() {
    // -----------------------------------------------------------------
    // 1. 不可变绑定 (Immutable Binding)
    // -----------------------------------------------------------------
    // 默认不加 mut，该绑定只读
    let immutable_binding = 1;

    // -----------------------------------------------------------------
    // 2. 可变绑定 (Mutable Binding)
    // -----------------------------------------------------------------
    // 显式添加 mut 修饰符，允许后续修改绑定的值
    let mut mutable_binding = 1;

    println!("Before mutation: {}", mutable_binding);

    // 正确：可变绑定可以被重新赋值/原地修改
    mutable_binding += 1;

    println!("After mutation: {}", mutable_binding);

    // -----------------------------------------------------------------
    // 3. 故意触发编译器报错 (已注释，供踩坑实验)
    // -----------------------------------------------------------------
    // 尝试修改不可变变量（解开下一行注释将直接导致编译失败）
    // immutable_binding += 1; // Error[E0384]: cannot mutate immutable variable `immutable_binding`

    let mut unused_mut_variable = 10;
    println!("val: {}", unused_mut_variable);
    // 注意：声明了 mut，但后续没有任何修改操作！ 这里可以clippy有建议修改为不可变绑定

    // -----------------------------------------------------------------
    // 4. 拓展：只读绑定的地址观察（底层验证）
    // -----------------------------------------------------------------
    println!("--- 内存地址观察 ---");
    println!("immutable_binding addr: {:p}", &immutable_binding);
    println!("mutable_binding   addr: {:p}", &mutable_binding);
}