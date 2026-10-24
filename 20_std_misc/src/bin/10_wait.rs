// ==============================================================================
// 【核心机制精读总结】
// 1. 痛点：父进程在子进程之前退出了，子进程变成了孤儿进程；或者子进程退出了，父进程不回收它，变成僵尸进程。
// 2. 设计：`child.wait()` 提供了明确的同步原语。调用它后，当前线程挂起，直到子进程彻底死亡。
//    同时 `wait()` 会收割（Reap）该进程，拿回它的退出状态码（ExitStatus），将 OS 资源清空。
// ==============================================================================

use std::process::Command;

fn main() {
    // 启动一个执行 `sleep 5` 的后台进程
    // 因为这里用的是 `.spawn()`，所以命令下达后，Rust 瞬间继续往下执行，不会等它。
    let mut child = Command::new("sleep").arg("5").spawn().unwrap();

    // 如果把下面这行注释掉，你会发现程序瞬间结束，而实际上那个 sleep 5 还在你的操作系统后台偷偷跑！
    // child.wait().unwrap();
    // 【底层系统调用 waitpid】：
    // 调用 child.wait() 会引发操作系统的 `waitpid` 系统调用。
    // 父进程挂起，CPU 交还给调度器。
    // 5秒后子进程退出，OS 唤醒父进程，回收僵尸进程，返回包含退出码的 Result。
    let result = child.wait().unwrap();
    println!("child exited with status: {}", result);

    println!("reached end of main");
}