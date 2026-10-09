// 13.3 cfg 条件编译与 cfg! 宏
// 本例展示如何利用 #[cfg(...)] 进行代码级别的条件编译，以及使用 cfg!(...) 宏在逻辑分支中求值。

// 只有当目标操作系统是 Linux 时，该函数才会被编译进二进制文件中
#[cfg(target_os = "linux")]
fn are_you_on_linux() {
    println!("You are running linux!");
}

#[cfg(target_os = "linux")]
fn are_you_on_linux() {
    this_function_does_not_exist(); // 编译期如果不在 linux 环境，这里连错都不会报！
}

// 当目标操作系统 *不是* Linux 时 (使用 not(...) 逻辑非)，该函数才会被编译
#[cfg(not(target_os = "linux"))]
fn are_you_on_linux() {
    println!("You are *not* running linux!");
}

fn main() {
    // 根据当前 target_os，在编译期只会有一个 are_you_on_linux 函数被保留
    are_you_on_linux();

    println!("Are you sure?");

    // cfg!(...) 宏在编译期展开为布尔字面量 true 或 false
    // 注意：无论评估结果如何，if 和 else 里的代码都必须能通过语法与类型检查！
    if cfg!(target_os = "linux") {
        println!("Yes. It's definitely linux!");
    } else {
        println!("Yes. It's definitely *not* linux!");
    }
}