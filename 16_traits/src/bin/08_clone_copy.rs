// src/bin/08_clone_copy.rs

// 1. 一个不拥有任何外部资源的单元结构体（Unit Struct）
// 【注意】：Copy 依赖于 Clone，因此我们必须同时 derive 这两个特征。
// 因为它内部没有任何堆资源，完全由栈上的纯数据（或空）组成，所以可以安全地实现 Copy。
#[derive(Debug, Clone, Copy)]
struct Unit;

// 2. 一个包含堆资源的元组结构体（Tuple Struct），实现了 `Clone` 特征。
// 【注意】：这个结构体绝对**不能**实现 `Copy`，因为 `Box<T>` 在堆上动态分配内存，
// 按位复制会导致两个 Box 指向同一块堆内存，从而引发二次释放（Double Free）等内存安全灾难。
#[derive(Clone, Debug)]
struct Pair(Box<i32>, Box<i32>);

fn main() {
    // ----------------------------------------------------
    // 演示一：Copy 特征的隐式复制（Implicit Copy）
    // ----------------------------------------------------
    let unit = Unit;

    // 复制 `Unit` —— 这是一个隐式复制，而不是所有权移动！
    // 因为 Unit 实现了 Copy，赋值操作会自动在栈上对比特位进行复制。
    let copied_unit = unit;

    // 验证：两个 `Unit` 实例可以被独立使用，原变量并没有失效。
    println!("original unit: {:?}", unit);
    println!("copied unit: {:?}", copied_unit);

    // ----------------------------------------------------
    // 演示二：非 Copy 类型的所有权移动（Move Semantics）
    // ----------------------------------------------------
    let pair = Pair(Box::new(1), Box::new(2));
    println!("original pair: {:?}", pair);

    // 将 `pair` 赋值给 `moved_pair` —— 发生所有权移动（Move）！
    // 因为 Pair 内部含有 `Box<T>`，它没有实现 `Copy`，所以默认触发移动语义。
    let moved_pair = pair;
    println!("moved pair: {:?}", moved_pair);

    // 【编译错误演示】：
    // `pair` 已经失去了所有权（其堆内存指针的所有权已转移给 moved_pair），因此无法再访问。
    // 如果取消下面这行代码的注释，编译器会直接报错（Borrow Checker 检查失败）。
    // println!("original pair after move: {:?}", pair);

    // ----------------------------------------------------
    // 演示三：Clone 特征的显式深拷贝（Explicit Clone）
    // ----------------------------------------------------
    // 与 Copy 不同，Clone 是显式的 —— 我们必须明确调用 `.clone()` 方法。
    // 这会在堆上重新分配一块内存，完整复制 Box 内部包裹的整型数据。
    let cloned_pair = moved_pair.clone();

    // 使用标准库的 drop 函数提前显式丢弃 moved_pair
    drop(moved_pair);

    // 【编译错误演示】：
    // `moved_pair` 已经被显式 drop 销毁了，无法再访问。
    // if 尝试取消注释：println!("moved and dropped pair: {:?}", moved_pair); -> 编译报错。

    // 【结论】：
    // 从 `.clone()` 拿到的 `cloned_pair` 拥有独立的堆内存，因此可以继续正常使用！
    println!("cloned pair (survived after original is dropped): {:?}", cloned_pair);
}