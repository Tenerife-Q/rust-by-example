fn main() {
    // 1. 基础打印与变量直接捕获（现代 Rust 最常用写法）
    let number: f64 = 1.0;
    let width: usize = 5;
    println!("{number:>width$}"); // 右对齐，宽度为 5

    // 2. 位置参数与命名参数
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");
    println!("{subject} {verb} {object}",
             object = "the lazy dog",
             subject = "the quick brown fox",
             verb = "jumps over");

    // 3. 进制打印（开发密码学、硬件接口、区块链时极常用）
    println!("Base 10: {:<10}", 69420);
    println!("Base 2 : {:<10b}", 69420); // 二进制
    println!("Base 16: {:<10x}", 69420); // 十六进制小写

    // 4. 宽度与填充（例如生成固定长度的流水号/哈希补零）
    println!("{number:0>5}", number = 1); // 输出 "00001"
    println!("{number:0<5}", number = 1); // 输出 "10000"

    // 5. 精度控制（打印浮点数）
    let pi = 3.141592;
    println!("Pi is roughly {:.3}", pi); // 保留 3 位小数，输出 3.142
}