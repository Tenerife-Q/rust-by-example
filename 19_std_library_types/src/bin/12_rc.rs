// ch19_std_library_types/src/bin/12_rc.rs

use std::rc::Rc;

fn main() {
    // 准备一个拥有所有权的 String 堆数据
    let rc_examples = "Rc examples".to_string();

    {
        println!("--- rc_a is created ---");
        
        // 【底层慢动作解密：所有权移交与 RcBox 堆分配】
        // 1. `rc_examples` 的所有权被移交给 `Rc::new`。
        // 2. 在堆上开辟 `RcBox`，内部包含：strong = 1, weak = 1, value = "Rc examples"。
        // 3. 栈上的 `rc_a` 仅仅是一个 8 字节的指针。
        let rc_a: Rc<String> = Rc::new(rc_examples);
        
        // 此时强引用计数为 1
        println!("Reference Count of rc_a: {}", Rc::strong_count(&rc_a));

        {
            println!("--- rc_a is cloned to rc_b ---");

            // 【微观机制：Rc::clone 绝对不是深拷贝！】
            // 标准写法使用 Rc::clone(&rc_a) 而不是 rc_a.clone()，
            // 目的是在代码审查时一眼看出：这里只是“指针复制与计数器自增”，没有任何大内存分配！
            let rc_b: Rc<String> = Rc::clone(&rc_a);

            // 此时指向该堆内存的拥有者变成了 2 个
            println!("Reference Count of rc_b: {}", Rc::strong_count(&rc_b));
            println!("Reference Count of rc_a: {}", Rc::strong_count(&rc_a));

            // 【透明比对】：如果内部包裹的值相等，两个 Rc 就判定为相等
            println!("rc_a and rc_b are equal: {}", rc_a.eq(&rc_b));

            // 【Deref 自动解引用机制】：
            // Rc 实现了 Deref trait，所以它可以直接调用内部 String 的任何方法（如 .len()）
            println!("Length of the value inside rc_a: {}", rc_a.len());
            println!("Value of rc_b: {}", rc_b);

            println!("--- rc_b is dropped out of scope ---");
        } // <-- 【作用域结束点 1】：
          // `rc_b` 离开作用域被销毁！
          // 堆上的 strong 计数器执行：2 - 1 = 1。
          // 因为计数器尚未归零，所以底层的 "Rc examples" 字符串完好无损！

        // 验证 rc_b 销毁后，rc_a 看到的强引用计数回落为 1
        println!("Reference Count of rc_a: {}", Rc::strong_count(&rc_a));

        println!("--- rc_a is dropped out of scope ---");
    } // <-- 【作用域结束点 2】：
      // `rc_a` 离开作用域被销毁！
      // 堆上的 strong 计数器执行：1 - 1 = 0。
      // 计数器归零！底层的 String 被调用析构，整个堆内存块被彻底安全释放。

    // ==========================================
    // 编译器所有权检查验证
    // ==========================================
    // 下面这行代码如果解开，会直接引发编译报错：
    // "borrow of moved value: `rc_examples`"
    // 因为在创建 rc_a 时，rc_examples 已经被 move 进了 Rc 中，原始变量已经失效！
    // println!("rc_examples: {}", rc_examples);
    // TODO ^ Try uncommenting this line（保留官方原版练习提示）
}