//! 3.2.4 Testcase: linked-list (链表案例)
//! 运行命令：cargo run -p ch03_custom_types --bin 06_enum_linked_list
//! 静态分析：cargo clippy -p ch03_custom_types --bin 06_enum_linked_list

#![allow(dead_code)]

// 将 List 的变体直接引入当前作用域，后续可以直接写 Cons 和 Nil
use crate::List::*;

/// 单链表枚举定义
enum List {
    /// Cons 节点：包含一个元素 u32，以及一个指向下一个 List 节点的堆指针 Box<List>
    /// 💡 为什么必须用 Box<List>？
    /// Rust 编译期必须确定类型在栈上的固定大小。直接写 `Cons(u32, List)` 会导致递归嵌套、占用无限内存 (E0072 报错)。
    /// Box<T> 是独占堆指针，在栈上仅占 8 字节 (64位系统)，将无限递归打破为固定大小的指针引用。
    Cons(u32, Box<List>),
    /// Nil 表示链表的末尾节点 (空节点)
    Nil,
}

impl List {
    /// 构造函数：创建一个空链表
    fn new() -> List {
        Nil
    }

    /// 前向追加节点
    /// - 参数 `self` (所有权转移)：吃掉旧链表，把它变成新节点的 tail
    fn prepend(self, elem: u32) -> List {
        // 将旧链表 self 移入堆内存 Box 中，作为新 Cons 节点的第二个元素返回
        Cons(elem, Box::new(self))
    }

    /// 计算链表长度
    /// - 参数 `&self` (不可变借用)：只读访问，不消耗链表所有权
    fn len(&self) -> u32 {
        // 对 *self 进行模式解构
        match *self {
            // 💡 关键点：ref tail 模式匹配
            // 由于 self 是借用来的 (&List)，我们不能把内部的 Box<List> Move 出来！
            // `ref tail` 声明 tail 为对 Box<List> 的借用引用 (&Box<List>)，避免发生所有权移出报错。
            Cons(_, ref tail) => 1 + tail.len(),
            // 递归基准条件 (Base Case)：空节点长度为 0
            Nil => 0,
        }
    }

    /// 格式化输出链表内容为 String
    fn stringify(&self) -> String {
        // 💡 关键点：Rust 2018 Match Ergonomics (匹配智能推导)
        // 直接匹配引用 `self`，Rust 会自动将 head 推导为 &u32，tail 推导为 &Box<List>，
        // 效果与上面手动写 `ref tail` 完全相同，代码更干净。
        match self {
            Cons(head, tail) => {
                // format! 宏在堆上动态构建并返回 String
                format!("{}, {}", head, tail.stringify())
            }
            Nil => {
                format!("Nil")
            }
        }
    }
}

fn main() {
    // 1. 创建一个空链表 (list = Nil)
    let mut list = List::new();

    // 2. 连续追加节点：prepend 会吃掉旧 list 并返回更新后的新 list
    list = list.prepend(1); // list = Cons(1, Nil)
    list = list.prepend(2); // list = Cons(2, Cons(1, Nil))
    list = list.prepend(3); // list = Cons(3, Cons(2, Cons(1, Nil)))

    // 3. 打印链表状态
    println!("linked list has length: {}", list.len());
    println!("{}", list.stringify());

    // ==========================================
    // 💡 底层内存与踩坑验证区间
    // ==========================================

    // 验证内存固定大小：
    // 即使链表可以无限延长，List 枚举在栈上的物理大小依然固定为 16 字节
    // (Tag 判别值 1 字节 + u32 4 字节 + Box 指针 8 字节 + Padding 3 字节 = 16 字节)
    println!(
        "List enum size in memory: {} bytes",
        std::mem::size_of::<List>()
    );

    // //! TODO [踩坑练习 1]: 尝试将 len() 方法中的 `Cons(_, ref tail)` 改写为 `Cons(_, tail)`，
    // //! 运行 `cargo check` 观察编译器关于 "cannot move out of `*self` which is behind a shared reference" 的报错。
    // 会出现 "cannot move out of `*self` which is behind a shared reference" 的编译错误。

    // //! TODO [思考练习 2]: 这里的 len() 和 stringify() 都采用了递归调用。
    // //! 思考：如果链表包含 1,000,000 个节点，运行 len() 会发生什么？(提示：栈溢出 Stack Overflow)。
    // 运行 len() 会导致栈溢出，因为每次递归调用都会在栈上分配新的栈帧，
    // 当链表非常长时，栈空间会被耗尽。
}