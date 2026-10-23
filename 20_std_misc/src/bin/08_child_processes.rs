// ==============================================================================
// 【核心机制精读总结】
// 1. 设计模式：`Command` 结构体使用了经典的“建造者模式（Builder Pattern）”。
//    它允许你通过链式调用（`.arg()`, `.env()`, 等）配置好要执行的进程上下文，然后一键点火。
// 2. 底层系统调用：调用 `.output()` 时，Rust 底层在 Unix 系统上执行了 `fork()` + `execvp()`。
//    它会挂起当前线程，静静等待子进程退出，并将子进程的所有输出缓冲到内存中。
// 3. 容错转换：进程输出的纯粹是字节流 `Vec<u8>`。由于控制台输出可能存在乱码，
//    Rust 提供了极度安全的 `String::from_utf8_lossy`，遇乱码替换为 ，绝对不会 Panic。
// ==============================================================================

use std::process::Command;

fn main() {
    // 【建造者模式点火】：
    // 1. `Command::new("rustc")`: 寻找环境变量 PATH 中的 rustc 可执行文件。
    // 2. `.arg("--version")`: 追加命令行参数。
    // 3. `.output()`: 真正向 OS 发起创建子进程的系统调用，并阻塞等待它结束。
    let output = Command::new("rustc")
        .arg("--version")
        .output().unwrap_or_else(|e| {
            // 如果连 `rustc` 这个程序都找不到，或者权限不足，操作系统会拒绝创建进程，这里捕获错误。
            panic!("failed to execute process: {}", e)
        });

    // `output` 是一个 `process::Output` 结构体，包含了 `status` (退出码), `stdout`, `stderr`。
    if output.status.success() {
        // 【内存零拷贝与借用】：
        // `output.stdout` 属于 `Vec<u8>`（堆内存上的原始字节数组）。
        // `String::from_utf8_lossy` 会接收 `&[u8]` 切片。
        // 如果字节全合法，它会返回 `Cow::Borrowed(&str)`，完全不发生内存分配！
        // 如果有乱码，它才回退到堆分配返回 `Cow::Owned(String)`。这就是 Rust 榨干性能的极致细节！
        let s = String::from_utf8_lossy(&output.stdout);
        print!("rustc succeeded and stdout was:\n{}", s);
    } else {
        // 如果进程返回非零退出码（比如内部发生错误），通常错误信息写在 stderr 中
        let s = String::from_utf8_lossy(&output.stderr);
        print!("rustc failed and stderr was:\n{}", s);
    }
}