// src/bin/raii.rs
// 第 15 章：作用域规则 - 15.1 RAII 与析构函数 (Drop)

// 定义一个自定义结构体，用于演示 Drop 特征
struct ToDrop {
    name: &'static str,
}

// 为 ToDrop 实现 Drop 特征，自定义析构时的行为
impl Drop for ToDrop {
    fn drop(&mut self) {
        println!("> [Destructor] '{}' 正在被析构，释放其占用的资源。", self.name);
    }
}

// 演示堆内存分配与 RAII 自动回收
fn create_box() {
    // 在堆上分配一个 u32 整数
    let _box1 = Box::new(3132);
    // `_box1` 在此函数作用域结束时被销毁，其指向的堆内存被自动释放
}

fn main() {
    println!("=== 1. RAII 与堆内存自动回收演示 ===");

    // 在堆上分配变量 `_box2`
    let _box2 = Box::new(5132);

    {
        // 进入嵌套作用域
        let _box3 = Box::new(4132);
        println!("进入嵌套作用域：_box3 已创建。");
        // `_box3` 在此大括号结束时销毁，堆内存立即释放
    }
    println!("已退出嵌套作用域，_box3 的内存已被安全回收。");

    // 循环创建大量 Box，验证不会发生内存泄漏
    for _ in 0..3 {
        create_box();
    }
    println!("多次调用 create_box() 结束，RAII 确保无任何堆内存泄漏。");

    println!("\n=== 2. 自定义 Drop 特征析构函数演示 ===");

    {
        let _x = ToDrop { name: "对象 A" };
        let _y = ToDrop { name: "对象 B" };
        println!("正在主函数嵌套作用域内，'对象 A' 与 '对象 B' 已就绪。");
        // 析构函数drop()将在作用域结束时自动调用，释放资源，隐式调用，不用也不能显示调用
        // 离开当前嵌套作用域时，析构顺序遵循“后进先出”（LIFO）原则：
        // 先析构 _y ("对象 B")，再析构 _x ("对象 A")
    }

    println!("已离开嵌套作用域，Drop 演示完毕。");
    // `_box2` 在此处（main 函数结束时）被销毁并释放堆内存
}