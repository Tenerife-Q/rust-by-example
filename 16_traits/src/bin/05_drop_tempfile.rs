// src/bin/05_drop_tempfile.rs

use std::fs::File;
use std::path::PathBuf;

struct TempFile {
    file: File,       // 标准库的文件句柄结构体
    path: PathBuf,    // 文件在文件系统中的路径
}

impl TempFile {
    fn new(path: PathBuf) -> std::io::Result<Self> {
        // 调用标准库的 File::create，在磁盘上创建文件并返回一个文件句柄
        // 注意：File::create() 如果遇到同名文件会直接将其覆盖
        let file = File::create(&path)?;
        Ok(Self { file, path })
    }
}

// ==========================================
// 核心：自定义 Drop 实现与执行顺序解析
// ==========================================
impl Drop for TempFile {
    fn drop(&mut self) {
        // 原理剖析：
        // 1. 当 TempFile 离开作用域时，首先执行这个自定义的 drop 方法。
        // 2. 此时，底层的文件句柄（self.file）仍然处于“打开（Open）”状态。
        // 3. 我们调用标准库的 std::fs::remove_file，通过文件路径将该文件从操作系统的目录中删除/取消链接。
        if let Err(e) = std::fs::remove_file(&self.path) {
            eprintln!("Failed to remove temporary file: {}", e);
        }
        println!("> Dropped temporary file: {:?}", self.path);
        
        // 当这个自定义 drop 函数执行完并返回后，
        // Rust 编译器会自动开始销毁 TempFile 内部的各个字段（Field Destructors）：
        //   - 先销毁 self.file（触发 File 自身的 Drop，向操作系统发送系统调用关闭文件描述符/句柄）
        //   - 后销毁 self.path（释放 PathBuf 在堆上分配的字符串内存）
    }
}

fn main() -> std::io::Result<()> {
    // 场景 A：块级作用域（Block Scope）的自动清理
    {
        let _temp = TempFile::new("test.txt".into())?;
        println!("Temporary file created");
        // 当代码运行到这里大括号结束时：
        // 1. 触发 `_temp` 的 `Drop::drop`（删除了磁盘上的 "test.txt" 文件）。
        // 2. 接着自动销毁 `file` 字段（关闭底层文件句柄）。
    }
    println!("End of scope: file should be cleaned up");

    // 场景 B：使用 std::mem::drop 进行提前手动清理
    let temp2 = TempFile::new("another_test.txt".into())?;
    
    // 通过标准库的 drop 函数提前夺走 temp2 的所有权并立即销毁它
    drop(temp2); 
    println!("Manually dropped file");

    Ok(())
}