// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：多线程如何安全地互相发消息？如果用全局共享队列，往往要操心各种互斥锁。
// 2. 官方设计：提供 `std::sync::mpsc` (多生产者，单消费者) 通道。
//    - `Sender` 可以被无脑 `Clone`，分发给无数个子线程（多生产者）。
//    - `Receiver` 绝对不能被 Clone，只能留在主线程独享（单消费者），从类型系统杜绝消费冲突。
// 3. 底层流转慢动作：
//    - `send(T)` 时，实际上发生了 **所有权转移 (Move)**。数据 `T` 的所有权顺着管道流到了接收端，
//      发送端再也无法访问它（这就彻底避免了多个线程改同一块内存的数据竞争！）。
//    - `recv()` 是阻塞的（底层调用 OS 原语挂起当前线程），直到有消息到来或所有 Sender 都被 Drop。
// ==============================================================================

use std::sync::mpsc::{Sender, Receiver};
use std::sync::mpsc;
use std::thread;

static NTHREADS: i32 = 3;

fn main() {
    // 创建一个通道。通道包含两个端点：发送端 `Sender<T>` 和接收端 `Receiver<T>`。
    // 【编译器类型推导机制】：
    // 这里显式标注了 `(Sender<i32>, Receiver<i32>)`。实际上，就算你不写类型，
    // 只要你在下面执行了 `tx.send(id)` (id 是 i32)，Rust 的全局类型推断系统
    // 就会自动回溯推导出这里的 `T` 是 `i32`。
    let (tx, rx): (Sender<i32>, Receiver<i32>) = mpsc::channel();
    
    let mut children = Vec::new();

    for id in 0..NTHREADS {
        // 【底层慢动作 - 为什么需要 clone？】
        // 通道的发送端 `tx` 虽然只有一个，但由于它是 MPSC 模型，它实现了 `Clone` trait。
        // 每次 clone 都会在底层增加一次原子引用计数（Atomic Reference Count）。
        // 只有克隆出一个专属的 `thread_tx`，才能将其 `move` 进单独的子线程中。
        let thread_tx = tx.clone();

        // 每个子线程都将通过自己的 sender 发送当前线程的 id
        let child = thread::spawn(move || {
            // 【闭包捕获与所有权流转】：
            // 1. `move` 关键字强制闭包夺取 `thread_tx` 和 `id` 的所有权。
            // 2. `thread_tx.send(id)` 会将 `id` 发送到通道中。如果 `id` 是一个没有实现 Copy 的堆内存对象（比如 String），
            //    调用 `send` 之后，在这个闭包里就再也不能使用这个 String 了！这就是“通过通信转移所有权”。
            // 3. `.unwrap()`: 如果接收端 `rx` 已经被销毁（Drop），send 会报错。这里简单粗暴地 unwrap。
            thread_tx.send(id).unwrap();

            // send 是非阻塞操作（non-blocking）。
            // OS 会把消息丢进通道底层的无锁队列（Lock-free queue）或者互斥队列中，然后线程会立刻往下走。
            println!("thread {} finished", id);
        });

        children.push(child);
    }

    // 这里，所有的消息都会被收集
    let mut ids = Vec::with_capacity(NTHREADS as usize);
    for _ in 0..NTHREADS {
        // 【底层阻塞挂起机制】：
        // 1. `rx.recv()` (receive 的缩写) 是一个阻塞方法。
        // 2. 如果通道里没有消息，主线程就会被 OS 挂起（Parked），不消耗 CPU，直到通道里有新消息唤醒它。
        // 3. 为什么不用 while rx.recv().is_ok()？因为在这个例子中，主线程里还保留着最初始的那个 `tx`。
        //    只要还有任何一个 `Sender` 存活，`recv()` 就会一直阻塞死等。为了避免死锁，这里精确循环 `NTHREADS` 次。
        ids.push(rx.recv().unwrap());
    }

    // 阻塞主线程，等待所有子线程彻底执行完毕退出
    for child in children {
        child.join().expect("oops! the child thread panicked");
    }

    // 打印接收到的消息。由于线程调度由 OS 决定，收集到的数字顺序大多是乱序的！
    println!("{:?}", ids);
}