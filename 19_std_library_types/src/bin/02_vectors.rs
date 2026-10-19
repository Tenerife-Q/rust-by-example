// ch19_std_library_types/src/bin/02_vectors.rs

// 官方原版提示：更多 Vec 方法可以查阅 std::vec 模块文档
fn main() {
    // ==========================================
    // 1. 迭代器收集到动态数组 (Iterator Collect)
    // ==========================================
    // 【底层慢动作解密：FromIterator】
    // `0..10` 构造了一个惰性求值的范围迭代器（Range<i32>）。
    // `.collect()` 是急切求值（Eager evaluation），它通过类型推导查找到
    // `Vec<i32>` 实现了 `FromIterator` trait。
    // 底层会根据迭代器的 `size_hint()` 预先分配精确大小的堆内存（cap=10, len=10），避免二次扩容。
    let collected_iterator: Vec<i32> = (0..10).collect();
    println!("Collected (0..10) into: {:?}", collected_iterator);

    // ==========================================
    // 2. 宏初始化 (vec! Macro)
    // ==========================================
    // `vec!` 宏在编译期会脱糖为先创建指定容量的空 Vec，再依次进行 `push` 操作。
    // 注意：这里必须加上 `mut` 关键字，因为向 Vec 插入元素需要独占修改其栈上的 `len` 和堆内存。
    let mut xs = vec![1i32, 2, 3];
    println!("Initial vector: {:?}", xs);

    // ==========================================
    // 3. 动态入栈 (Push)
    // ==========================================
    println!("Push 4 into the vector");
    // 插入元素到末尾。如果底层已满，会在堆上申请新内存并迁移数据。
    xs.push(4);
    println!("Vector: {:?}", xs);

    // ==========================================
    // 4. 不可变性约束 (Immutability Constraint)
    // ==========================================
    // 下面这行代码会导致编译报错，因为 `collected_iterator` 没有被声明为 `mut`。
    // Rust 强制规定：改变栈上的 `len` 或修改堆中内容必须持有可变绑定（&mut）。
    // collected_iterator.push(0);
    // FIXME ^ Comment out this line（已按官方练习要求注释保留，解除注释可验证编译器错误）

    // ==========================================
    // 5. 长度与索引查询 (Length & Indexing)
    // ==========================================
    // `.len()` 返回当前实际包含的元素个数（即栈上的 len 字段），时间复杂度 O(1)。
    println!("Vector length: {}", xs.len());

    // 【底层脱糖机制】：`xs[1]` 等价于 `*std::ops::Index::index(&xs, 1)`
    // 索引从 0 开始。在 debug 模式和 release 模式下，索引操作都会执行边界断言：
    // 如果 index >= len，则立即发生 panic，从而保障内存安全性。
    println!("Second element: {}", xs[1]);

    // ==========================================
    // 6. 出栈弹出元素 (Pop)
    // ==========================================
    // `pop()` 会移除末尾元素并返回 `Option<T>`。
    // 若 Vec 为空则返回 None；若非空则返回 Some(value)，同时栈上的 `len` 减 1。
    // 注意：`pop()` 并不会缩减堆上分配的 `cap`（容量保留供后续使用）。
    println!("Pop last element: {:?}", xs.pop());

    // ==========================================
    // 7. 越界访问惩罚 (Out of bounds panic)
    // ==========================================
    // 经过 pop() 后，此时 xs 只剩下 3 个元素（索引 0, 1, 2）。
    // 尝试访问 `xs[3]` 将在运行时直接抛出 panic:
    // "index out of bounds: the len is 3 but the index is 3"
    // println!("Fourth element: {}", xs[3]);
    // FIXME ^ Comment out this line（已按官方练习要求注释保留，解除注释可验证运行时崩溃）

    // ==========================================
    // 8. 不可变迭代遍历 (Immutable Iteration)
    // ==========================================
    println!("Contents of xs:");
    // 【底层微观慢动作】：
    // `xs.iter()` 产生一个借用迭代器，产出的项类型为 `&i32`（对堆内元素的只读借用）。
    // 整个循环期间，xs 处于“被共享借用”状态，期间禁止调用 `xs.push()`，防止指针失效！
    for x in xs.iter() {
        println!("> {}", x);
    }

    // ==========================================
    // 9. 结合 enumerate 进行计数遍历
    // ==========================================
    // `enumerate()` 是一个迭代器适配器（Iterator Adapter），
    // 将原迭代器产出的元素包装为元组 `(i, val)`，其中 `i` 是从 0 开始自增的 `usize`。
    for (i, x) in xs.iter().enumerate() {
        println!("In position {} we have value {}", i, x);
    }

    // ==========================================
    // 10. 可变迭代遍历与原地修改 (Mutable Iteration)
    // ==========================================
    // 【底层微观慢动作】：
    // `xs.iter_mut()` 产生一个独占借用迭代器，产出的项类型为 `&mut i32`。
    // 通过解引用运算符 `*x`，我们可以直接修改堆内存上对应位置的原始数值。
    for x in xs.iter_mut() {
        *x *= 3;
    }
    println!("Updated vector: {:?}", xs);

} // <-- 离开作用域：触发 xs 和 collected_iterator 的 `Drop`，释放堆内存。