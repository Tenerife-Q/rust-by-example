// ch18_error_handling/src/bin/01_panic.rs
// 目标：深入探索 panic! 触发时，栈展开过程中的 RAII 资源回收与多线程隔离特性。

use std::thread;

/// 定义一个观察者结构体，用于在析构时向控制台报到
struct DroppableResource {
    name: &'static str,
}

impl DroppableResource {
    fn new(name: &'static str) -> Self {
        println!("  [资源分配] {} 已初始化", name);
        Self { name }
    }
}

// 实现 Drop 特征：当变量离开作用域被销毁时触发
impl Drop for DroppableResource {
    fn drop(&mut self) {
        println!("  [RAII 析构] {} 正在被安全清理释放！", self.name);
    }
}

fn risky_drink(beverage: &str) {
    // 构造栈上局部变量
    let _cup = DroppableResource::new("玻璃杯");
    let _straw = DroppableResource::new("吸管");

    if beverage == "lemonade" {
        println!("  -> 检测到含有高糖柠檬水，准备触发不可恢复错误！");
        // 当 panic! 发生时，由于默认是 unwind 策略：
        // 运行时会从此处沿调用栈往回寻找，确保 _straw 和 _cup 按逆序被 drop
        panic!("AAAaaaaa!!!! 喝到了柠檬水，致命错误！");
    }

    println!("  -> 成功喝下 {}，精神爽朗。", beverage);
}

fn main() {
    println!("=== 1. 正常路径执行测试 ===");
    risky_drink("纯净水");

    println!("\n=== 2. 在独立子线程中触发 panic! 并观察展开机制 ===");
    // 在子线程运行，防止主线程直接退出，便于我们观测 JoinHandle 的捕获能力
    let handle = thread::spawn(|| {
        println!("  [子线程启动] 进入 risky_drink...");
        risky_drink("lemonade");
        println!("  [子线程代码] 这句话永远不可能被打印！");
    });

    // 等待子线程结束，捕获其退出状态
    match handle.join() {
        Ok(_) => println!("子线程正常退出。"),
        Err(panic_payload) => {
            println!("  [主线程捕获成功] 子线程发生了 panic，但主线程依然健在！");
            // payload 往往是一个包含 panic 信息的 &str 或 String
            if let Some(msg) = panic_payload.downcast_ref::<&str>() {
                println!("  [捕获到的崩溃原因]: {}", msg);
            }
        }
    }

    println!("\n=== 3. 验证完毕：主线程安全存活退出 ===");
}