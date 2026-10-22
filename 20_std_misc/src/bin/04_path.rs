// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：为什么不能直接用 `String` 或 `&str` 来操作文件路径？
// 2. 官方设计：抽象出专门的 `Path` 和 `PathBuf` 类型（正如 `str` 对应 `String`）。
//    - `Path` (借用/不可变)：代表底层文件系统的路径。
//    - `PathBuf` (拥有所有权/可变)：可以在原地进行增删修改。
// 3. 底层编码解密：它们内部并没有使用 UTF-8 的 `String`，而是使用了一个叫 `OsString` / `OsStr` 的黑盒。
//    - 在 Unix 上，`OsString` 实际上是对 `Vec<u8>`（裸字节）的极薄封装。
//    - 在 Windows 上，是对 `Vec<u16>`（WTF-8 编码，一种兼容残缺 UTF-16 的变体）的封装。
// 4. 强制的安全性：把 `Path` 转换回 `&str` 不是零成本的，也不是必定成功的！编译器强制你必须
//    处理转换失败（返回 Option）的情况，彻底杜绝了路径编码引发的静默崩溃。
// ==============================================================================

use std::path::Path;

fn main() {
    // // Create a `Path` from an `&'static str`
    // 从一个字面量创建一个借用的 `Path` 引用
    // 【底层剥丝抽茧】：`Path::new` 是一个零成本抽象（Zero-cost abstraction）。
    // 它底层仅仅是用 `transmute` 级别的方法，把 `&str` 的指针地址换上了 `&Path` 的外衣，没有发生任何内存拷贝！
    let path = Path::new(".");

    // // The `display` method returns a `Display`able structure
    // 路径不能直接用 `{}` 打印（因为它不一定实现了 Display），
    // 必须调用 `display()` 方法。这会返回一个实现了格式化 trait 的辅助结构体。
    // （如果遇到非 UTF-8 字符，display 会安全地将其替换为 ）
    let _display = path.display();

    // // `join` merges a path with a byte container using the OS specific separator, and returns a `PathBuf`
    // `join` 会根据不同操作系统（Windows 的 `\` 或 Unix 的 `/`）自动拼接路径。
    // 【类型推演与内存流转】：由于拼接后产生了新的数据，不能再借用了！
    // 所以 `join` 在底层分配了堆内存，返回的是一个拥有所有权的 `PathBuf`。
    let mut new_path = path.join("a").join("b");

    // // `push` extends the `PathBuf` with a `&Path`
    // 原地追加路径，复用 `new_path` 已经分配好的底层 `Vec` 容量，高效且不会产生新的堆分配。
    new_path.push("c");
    new_path.push("myfile.tar.gz");

    // // `set_file_name` updates the file name of the `PathBuf`
    // 神奇的 API：直接把路径最后的 "myfile.tar.gz" 剥离，替换为 "package.tgz"。
    new_path.set_file_name("package.tgz");

    // // Convert the `PathBuf` into a string slice
    // 尝试把 `PathBuf` 转换回普通的 Rust 字符串切片 `&str`
    // 【硬核关注点】：`to_str()` 返回的是 `Option<&str>`！
    // 操作系统完全可以存一个非 UTF-8 的奇葩文件名，此时返回 `None`。
    // 编译器强制我们用 match 处理这种不确定性！
    match new_path.to_str() {
        None => panic!("new path is not a valid UTF-8 sequence"),
        Some(s) => println!("new path is {}", s),
    }
}