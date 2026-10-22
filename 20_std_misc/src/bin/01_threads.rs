// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：多线程编程最怕“线程还在跑，数据已销毁”（悬垂引用）。
// 2. 官方设计初衷：通过所有权（Ownership）和生命周期（Lifetime），强制线程间
//    传递的数据必须是“所有权转移”或“具有 'static 生命周期”，从编译器层面杜绝内存不安全。
// 3. 底层运作：`thread::spawn` 会调用底层操作系统的 API 创建 Native OS 线程。
//    传入的闭包会被编译器翻译成一个实现了 `FnOnce`、`Send` 以及 `'static` bound 的匿名结构体。
// 4. 工业界怎么用：在并发计算、后台异步任务分发时大量使用；但在高并发 I/O 场景下，
//    通常会使用 Tokio 这样的异步运行时（绿色线程/协程），以避免 OS 线程切换的高昂开销。
// ==============================================================================

use std::thread;

const NTHREADS: u32 = 10;

// // This is the `main` thread
// 这是 `main` 线程，也就是主线程。当主线程结束时，所有未结束的后台线程都会被强制终止。
fn main() {
    // // Make a vector to hold the children which are spawned.
    // 创建一个动态数组，用于保存所有被 spawn 出来的子线程的“句柄”（JoinHandle）。
    // 【编译器脱糖机制】：`vec![]` 是一个宏，这里编译器会自动推导出 
    // `children` 的类型为 `Vec<thread::JoinHandle<()>>`。
    let mut children = vec![];

    for i in 0..NTHREADS {
        // // Spin up another thread
        // 启动（spin up）另一个线程
        // 【底层慢动作解密】：
        // 1. `thread::spawn` 的函数签名是 `pub fn spawn<F, T>(f: F) -> JoinHandle<T>`
        //    其中 `F: FnOnce() -> T + Send + 'static`。
        // 2. 为什么必须用 `move` 关键字？
        //    如果不加 `move`，闭包默认通过“引用”捕获外围变量 `i`。
        //    但 `spawn` 要求闭包具有 `'static` 生命周期（因为新线程可能比当前 `main` 活得更久）。
        //    如果只捕获 `&i`，一旦 for 循环进入下一次迭代或 main 退出，`&i` 就会变成悬垂引用！
        // 3. 加了 `move` 后发生了什么？
        //    因为 `u32` 实现了 `Copy` trait，`move` 强制将 `i` 按位复制（Copy）了一份，
        //    塞进了编译器为闭包偷偷生成的那个匿名结构体中。
        //    这样新线程内部就拥有了属于自己的、独一无二的 `i` 的拷贝，彻底切断了与外部 `i` 的联系！
        children.push(thread::spawn(move || {
            println!("this is thread number {}", i);
        }));
    }

    // // Wait for the thread to finish. Returns a result.
    // 遍历保存的所有线程句柄，等待它们逐一执行完毕。
    for child in children {
        // 【底层慢动作解密】：
        // 1. `child.join()` 是一次“阻塞调用”（Blocking call）。主线程执行到这里会被操作系统挂起，
        //    直到 `child` 代表的那个 OS 线程执行完毕。
        // 2. 返回值是一个 `Result`（精确地说是 `thread::Result<T>`）。
        //    如果子线程内部发生了 `panic!`，`join()` 会返回 `Err`，让主线程有机会捕获并处理崩溃。
        // 3. 这里用 `let _ =` 显式忽略了 `Result`，表示我们暂时不关心线程是否 panic。
        let _ = child.join();
    }
}