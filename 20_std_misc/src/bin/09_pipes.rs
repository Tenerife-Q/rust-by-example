// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：如何向另一个正在运行的进程里“打字”？写完了怎么告诉它“我写完了”？
// 2. 管道抽象：`Stdio::piped()` 在底层利用 OS 的 `pipe(2)` 系统调用创建了一个单向数据通道。
//    父进程持有写端，子进程继承读端。
// 3. 致命细节 (Drop 机制的实战神迹)：当你往子进程写完数据后，如果你不显式关闭（Drop）写端，
//    子进程会一直卡死等待更多输入！Rust 的所有权系统利用生命周期结束自动 Drop 的机制，
//    天然、优雅地解决了这个“EOF (End of File)”发送难题。
// ==============================================================================

use std::io::prelude::*; // 导入 write_all, read_to_string 等
use std::process::{Command, Stdio};

static PANGRAM: &'static str =
    "the quick brown fox jumps over the lazy dog\n";

fn main() {
    // 为了兼容多平台，利用宏进行平台判断。
    // Unix 下用 `wc` 统计字数，Windows 下用 `powershell` 及对应的指令。
    let mut cmd = if cfg!(target_family = "windows") {
        let mut cmd = Command::new("powershell");
        cmd.arg("-Command").arg("$input | Measure-Object -Line -Word -Character");
        cmd
    } else {
        Command::new("wc")
    };

    // 【管道对接与非阻塞启动】：
    // `.spawn()` 与前面的 `.output()` 不同，它是**非阻塞**的！
    // 它只负责把子进程拉起来，然后在内存中返回一个代表该进程的句柄 `Child`，父进程继续往下狂奔。
    let mut process = match cmd
        .stdin(Stdio::piped())  // 父进程：我要通过管道把数据灌给你！
        .stdout(Stdio::piped()) // 父进程：我要通过管道读取你的输出！
        .spawn() {
            Err(why) => panic!("couldn't spawn wc: {}", why),
            Ok(process) => process,
        };

    // 此时子进程 `wc` 已经在后台启动，卡在等待 stdin 输入的状态。

    // 【所有权转移与管道写入】：
    // 1. `process.stdin` 是一个 `Option<ChildStdin>`。
    // 2. 调用 `.take()` (此处源码用了 .unwrap() 获取并夺取可变引用)，
    //    本质上是拿到了通往子进程 stdin 的那个管道描述符。
    match process.stdin.unwrap().write_all(PANGRAM.as_bytes()) {
        Err(why) => panic!("couldn't write to wc stdin: {}", why),
        Ok(_) => println!("sent pangram to wc"),
    }

    // 【💀硬核生命周期大戏：EOF 的产生】：
    // 在上面的 match 语句中，`process.stdin.unwrap()` 实际上发生了所有权转移（获取了内部的值并离开 process）。
    // 当 match 语句块执行完毕，提取出的 `ChildStdin` 变量（没有被绑定到长期存活的变量上）立刻走到了生命周期尽头！
    // 编译器偷偷插入了一句 `drop(child_stdin)`。
    // 底层 OS 收到指令，关闭了这个管道。子进程 `wc` 瞬间收到了 `EOF` (End Of File) 信号！
    // `wc` 终于知道输入结束了，开始计算，并把结果吐到 stdout。

    // 【读取结果】：
    // 此时子进程开始向 stdout 输出。父进程在此处发起阻塞式读取。
    let mut s = String::new();
    match process.stdout.unwrap().read_to_string(&mut s) {// read_to_string 把 stdout 的字节流读进了堆上的 String
        Err(why) => panic!("couldn't read wc stdout: {}", why),
        Ok(_) => print!("wc responded with:\n{}", s),
        // 期望输出：1 9 44（1行 9个单词 44个字符）
    }
}