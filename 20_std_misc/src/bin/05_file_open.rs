// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：忘记关闭文件（文件描述符耗尽），或者对不存在的文件强行读取。
// 2. 官方设计：`File` 结构体包裹了操作系统的文件描述符（File Descriptor）。
//    - RAII 机制：`File` 拥有该句柄的所有权。当 `File` 离开作用域时，Rust 会自动调用它的
//      `Drop` trait（即析构函数），在底层替你执行 `close()` 系统调用！无需手动关闭！
// 3. 强制错误处理：所有 I/O 操作必然返回 `io::Result<T>`。不处理 `Result` 编译器会给警告，
//    直接取值必须用 `match` 或 `?` 宏解包。
// ==============================================================================

use std::fs::File;
use std::io::prelude::*; // 导入文件 I/O 必需的 trait 集合（如 Read, Write）
use std::path::Path;

fn main() {
    // // Create a path to the desired file
    // 准备我们要读取的路径
    let path = Path::new("hello.txt");
    let display = path.display();

    // // Open the path in read-only mode, returns `io::Result<File>`
    // 以只读模式打开文件。
    // 【底层操作系统调用】：这里实质上触发了 OS 级别的 `open(path, O_RDONLY)`。
    // 如果文件不存在、权限不足等，操作系统抛出错误，被 Rust 捕捉并包装为 `Err`。
    let mut file = match File::open(&path) {
        // 如果出错，优雅地打印出带有 OS 错误详情的原因 (why)
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    // // Read the file contents into a string, returns `io::Result<usize>`
    // 准备一个空字符串作为缓冲区。注意：String 底层是分配在堆上的动态数组。
    let mut s = String::new();
    
    // 【内存与 IO 流转慢动作】：
    // `read_to_string(&mut s)` 需要可变借用。
    // 底层会调用 OS 的 `read()`，把磁盘的数据读进内存。
    // 并且会一边读，一边动态对 `s` 底层的堆内存进行 `realloc`（扩容），
    // 最后校验读进来的字节流是否符合 UTF-8 编码！如果有任何乱码，这里就会返回 Err。
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => print!("{} contains:\n{}", display, s),
    }

    // // `file` goes out of scope, and the "hello.txt" file gets closed
    // 【编译器脱糖机制 - Drop】：
    // 大括号结束，`file` 这个变量的生命周期走到尽头。
    // 编译器会自动在此处插入 `drop(file)`。
    // `std::fs::File` 实现的 `Drop` 会安静地调用操作系统 API 关闭底层的 fd。一切安全无痛！
}