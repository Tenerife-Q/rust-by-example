//! 3.2 Enums (枚举)
//! 运行命令：cargo run -p ch03_custom_types --bin 02_enums
//! 静态分析：cargo clippy -p ch03_custom_types --bin 02_enums

// 隐藏未使用的代码警告
#![allow(dead_code)]

// 定义一个枚举来分类 Web 事件
// 注意：不同变体的数据类型与结构是完全独立的！
#[derive(Debug)]
enum WebEvent {
    // 1. 类单元变体 (Unit-like)
    PageLoad,
    PageUnload,
    // 2. 元组结构体变体 (Tuple-like)
    KeyPress(char),
    Paste(String), // 包裹了堆内存分配的 String，属于非 Copy 类型
    // 3. C 语言结构体变体 (Struct-like)
    Click { x: i64, y: i64 },
}

// 接收一个 WebEvent 枚举作为参数并进行匹配处理
fn inspect(event: WebEvent) {
    // match 模式匹配必须做到“穷尽性 (Exhaustive)”，即列出所有可能的变体
    // 不然报错 pattern '...' not covered
    match event {
        WebEvent::PageLoad => println!("page loaded"),
        WebEvent::PageUnload => println!("page unloaded"),
        // 解构元组变体内部的字符 c
        WebEvent::KeyPress(c) => println!("pressed '{}'.", c),
        // 解构元组变体内部的 String s (发生所有权转移 Move)
        WebEvent::Paste(s) => println!("pasted \"{}\".", s),
        // 解构结构体变体中的字段 x 和 y
        WebEvent::Click { x, y } => {
            println!("clicked at x={}, y={}.", x, y);
        }
    }
}

fn main() {
    let pressed = WebEvent::KeyPress('x');
    // `to_owned()` 将字符串字面量 (&str) 转换为有所有权的 String
    let pasted = WebEvent::Paste("my text".to_owned());
    let click = WebEvent::Click { x: 20, y: 80 };
    let load = WebEvent::PageLoad;
    let unload = WebEvent::PageUnload;

    // 注意：由于 pasted 的所有权在 inspect(pasted) 中已经被转移，
    // 下面的 println! 会触发编译错误，除非先为 WebEvent 派生 Debug。
    // 为 WebEvent 派生 Debug 特性，以便能够使用 {:?} 格式化输出
    // 最后会显示 pasted 变量的 Debug 输出，value borrowed here after move
    // 依次调用处理函数
    inspect(pressed);
    inspect(pasted);
    // println!("Inspecting pasted event: {:?}", pasted);
    inspect(click);
    inspect(load);
    inspect(unload);

    // ==========================================
    // 💡 底层原理思考：Enum 在内存中究竟占多少字节？
    // ==========================================
   // ==========================================
    // 💡 内存大小 32 字节拆解：
    // 1. Tag (判别值): 1 字节 (区分是哪个变体)
    // 2. Payload (最大负载): 24 字节 (由 Paste(String) 决定，包含 ptr, cap, len)
    // 3. Alignment (对齐): 8 字节 (因为内部包含 i64/usize)
    // 公式: (1 字节 Tag + 24 字节 Payload) = 25 字节 
    //      -> 向上补齐到 8 的倍数 = 32 字节 (包含 7 字节 Padding)
    // ==========================================
    println!(
        "WebEvent size in memory: {} bytes",
        std::mem::size_of::<WebEvent>()
    );

    // //! TODO [踩坑练习 1]: 尝试删掉 inspect 函数 match 中的某个变体（例如注释掉 WebEvent::PageUnload 分支），
    // //! 运行 `cargo check` 观察编译器的“non-exhaustive patterns”报错信息。

    // //! TODO [踩坑练习 2]: inspect(event) 接收的是 WebEvent 的值而非引用。
    // //! 尝试在 `inspect(pasted);` 后面再次打印 `pasted` 变量（需要先为 WebEvent 派生 Debug），
    // //! 观察编译器关于所有权转移 (use of moved value) 的报错。
}