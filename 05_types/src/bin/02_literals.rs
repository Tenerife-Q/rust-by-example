fn main() {
    // 1. 带后缀的字面量：在声明时直接赋予确切的物理类型
    let x = 1u8;   // 显式指定为 1 字节无符号整型 u8
    let y = 2_u32;  // 显式指定为 4 字节无符号整型 u32
    // 2u32 == 2_u32，Rust 编译器允许在数字和类型之间添加下划线 `_` 作为分隔符，增强可读性
    let z = 3f32;  // 显式指定为 4 字节单精度浮点数 f32

    // 2. 无后缀的字面量：依赖编译器默认推导规则
    let i = 1;     // 没有任何上下文约束，默认推导为 i32 (4 字节)
    let f = 1.0;   // 没有任何上下文约束，默认推导为 f64 (8 字节)

    // 3. 打印变量在内存中实际占用的字节数 (Size in Bytes)
    // std::mem::size_of_val 接收变量的引用 &var，返回其占用的字节大小
    println!("size of `x` (1u8)  in bytes: {}", std::mem::size_of_val(&x)); // 1
    println!("size of `y` (2u32) in bytes: {}", std::mem::size_of_val(&y)); // 4
    println!("size of `z` (3f32) in bytes: {}", std::mem::size_of_val(&z)); // 4
    println!("size of `i` (i32)  in bytes: {}", std::mem::size_of_val(&i)); // 4
    println!("size of `f` (f64)  in bytes: {}", std::mem::size_of_val(&f)); // 8
}