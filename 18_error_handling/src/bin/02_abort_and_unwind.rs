// ch18_error_handling/src/bin/02_abort_and_unwind.rs
// 目标：验证编译标志对 cfg!(panic = "...") 及 #[cfg(...)] 的影响，
//       并演示如果执行真正的 abort，Drop 析构函数会被完全绕过。

struct CleanupGuard;

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        println!("  >>> [Drop 执行成功] CleanupGuard 已被释放 <<<");
    }
}

// 对应 PDF Page 3 上半部：使用 cfg! 宏进行表达式级判断
fn check_panic_strategy_via_macro() {
    if cfg!(panic = "abort") {
        println!("[cfg! 宏判断] 当前编译策略已开启 abort：直接终止，跳过展开！");
    } else {
        println!("[cfg! 宏判断] 当前编译策略处于 unwind：支持栈回溯与析构展开。");
    }
}

// 对应 PDF Page 3 下半部：使用 #[cfg] 属性进行条件编译
#[cfg(panic = "unwind")]
fn check_panic_strategy_via_attr() {
    println!("[#[cfg] 属性判断] 只有当策略是 unwind 时，本函数才会被编译。");
}

#[cfg(not(panic = "unwind"))]
fn check_panic_strategy_via_attr() {
    println!("[#[cfg] 属性判断] 只有当策略非 unwind (即 abort) 时，本函数才会被编译。");
}

fn main() {
    // 创建一个守卫对象
    let _guard = CleanupGuard;

    println!("--- 策略探查 ---");
    check_panic_strategy_via_macro();
    check_panic_strategy_via_attr();

    println!("\n--- 执行完毕，准备退出 main 函数作用域 ---");
    // 正常退出 main 时，_guard 必然会被 Drop
}