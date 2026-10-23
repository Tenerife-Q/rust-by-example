// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：C 语言中通过 "w" 模式打开文件，写入时往往涉及烦琐的类型转换和缓冲区管理。
// 2. 官方设计：`File::create` 默认以“只写、如果存在则清空、如果不存在则创建”的模式调用 OS 接口。
//    配合 `write_all` 方法，实现对字节流的连续、安全写入。
// 3. 底层内存转换：Rust 的字符串 `&str` 在底层保证是合法的 UTF-8，
//    利用 `.as_bytes()` 可以将其“零成本（Zero-cost）”地转换为字节切片 `&[u8]`。
//    在这个过程中，没有发生任何数据的拷贝，只是编译器帮你换了一副“类型眼镜”！
// ==============================================================================

use std::fs::File;
use std::io::prelude::*; // 导入 write_all 等关键 trait
use std::path::Path;

// 硬编码的一段静态字符串字面量（存储在二进制文件的只读数据段 .rodata）
static LOREM_IPSUM: &str =
    "Lorem ipsum dolor sit amet, consectetur adipisicing elit, sed do eiusmod
tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam,
quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo
consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse
cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non
proident, sunt in culpa qui officia deserunt mollit anim id est laborum.
";

fn main() {
    let path = Path::new("lorem_ipsum.txt");
    let display = path.display();

    // 【底层系统调用】：
    // `File::create` 实际上是带有 `O_WRONLY | O_CREAT | O_TRUNC` 标志位的系统级 open 调用。
    // 如果没有权限写入当前目录，会直接返回 Err。
    let mut file = match File::create(&path) {
        Err(why) => panic!("couldn't create {}: {}", display, why),
        Ok(file) => file,
    };

    // 【慢动作解密 - 内存与写入流转】：
    // 1. `LOREM_IPSUM.as_bytes()` 将 `&str` (胖指针: 地址+长度) 转换为 `&[u8]` (依然是胖指针，但去除了UTF-8语意)。
    // 2. `file.write_all()` 会循环调用底层的 OS `write` API，直到切片里所有的字节都被成功写入磁盘。
    //    如果中途磁盘满了或者发生断电，它会精确捕获到局部失败并抛出 `Err`。
    // 3. 注意这里的 file 是 `mut` 的！因为在操作系统的视角下，向文件描述符中写入数据，
    //    会改变文件内部的“当前光标偏移量（Cursor Offset）”，这属于状态突变，必须要求可变借用！
    match file.write_all(LOREM_IPSUM.as_bytes()) {
        Err(why) => panic!("couldn't write to {}: {}", display, why),
        Ok(_) => println!("successfully wrote to {}", display),
    }

    // 同样，作用域结束，`Drop` trait 自动大显神威，关闭并冲刷（flush）文件描述符。
}