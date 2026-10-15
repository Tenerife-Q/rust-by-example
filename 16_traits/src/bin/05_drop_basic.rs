// src/bin/05_drop_basic.rs

struct Droppable {
    name: &'static str,
}

// ==========================================
// 1. Drop 特征实现与自动调用机制
// ==========================================
// 只要为结构体实现了 `Drop` 特征，当该类型的实例离开其词法作用域（Scope）时，
// Rust 编译器和运行时会自动调用此 `drop` 方法，无需开发者手动编写清理代码。
impl Drop for Droppable {
    fn drop(&mut self) {
        println!("> Dropping {}", self.name);
    }
}

fn main() {
    // 实例 _a 的生命周期贯穿整个 main 函数
    let _a = Droppable { name: "a" };

    // ------------------------------------------
    // 2. 作用域嵌套与析构顺序（栈式后进先出 LIFO）
    // ------------------------------------------
    // 代码块 A 开始
    {
        let _b = Droppable { name: "b" };

        // 代码块 B 开始
        {
            let _c = Droppable { name: "c" };
            let _d = Droppable { name: "d" };

            println!("Exiting block B");
            // 【离开代码块 B 的瞬间】
            // 内部变量按创建的逆序（LIFO）自动销毁：
            // 1. 先触发 _d 的 drop()
            // 2. 后触发 _c 的 drop()
        }
        println!("Just exited block B");

        // 【离开代码块 A 的瞬间】
        // 自动触发 _b 的 drop()
    }
    println!("Just exited block A");

    // ------------------------------------------
    // 3. 所有权转移与防 Double Free 机制
    // ------------------------------------------
    // 【重要安全准则】
    // 在 Rust 中，绝对禁止显式调用实例的成员析构函数（例如写成 `_a.drop()` 会直接触发编译报错），
    // 这样设计是为了防止开发者多次调用析构函数而引发致命的内存双重释放（Double Free）漏洞。
    //
    // 但我们可以通过标准库提供的全局函数 `std::mem::drop(_a)` 来提前释放资源：
    // - `drop` 函数的参数类型是按值传递（By Value，即 `T`）。
    // - 当执行 `drop(_a);` 时，变量 `_a` 的所有权被直接移交（Moved）进了 `drop` 函数内部。
    // - 随着 `drop` 函数执行完毕，`_a` 被立即销毁。
    // - 静态借用检查器（Borrow Checker）记录了 _a 的所有权已被转走，
    //   因此当程序运行到 main 函数末尾时，绝对不会对 _a 重复执行销毁，从而完美避免 Double Free。
    drop(_a);

    println!("end of the main function");
    // `_a` 在这里不会被再次 drop 销毁，因为它已经在此前被手动转移并释放了。
}