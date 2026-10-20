// ch19_std_library_types/src/bin/11_hashset.rs

use std::collections::HashSet;

fn main() {
    // ==========================================
    // 1. 初始化集合与自动去重 (IntoIterator & Collect)
    // ==========================================
    // 【底层慢动作】：
    // 从 Vec 生成 HashSet。如果 Vec 里有重复元素，collect 会在插入时自动去重。
    let mut a: HashSet<i32> = vec![1i32, 2, 3].into_iter().collect();
    let mut b: HashSet<i32> = vec![2i32, 3, 4].into_iter().collect();

    // ==========================================
    // 2. 插入新值与布尔返回值判定
    // ==========================================
    // 【insert 返回值机制】：
    // `insert(value)` 返回 bool 值：
    // - 集合中之前没有该元素 -> 成功插入，返回 true
    // - 集合中之前已有相同元素 -> 插入失败（新值覆盖旧值），返回 false
    assert!(a.insert(4));
    assert!(a.contains(&4)); // O(1) 时间复杂度，底层是哈希表查找

    // 下面这行代码展示了断言失败：
    // 因为集合 b 在初始化时已经包含了 4（vec![2, 3, 4]），所以 b.insert(4) 会返回 false！
    // 官方保留此行作为错误演示：
    // assert!(b.insert(4), "Value 4 is already in set B!");
    // FIXME ^ Comment out this line（已按官方练习要求注释，取消注释可验证 panic）

    b.insert(5);

    // ==========================================
    // 3. Debug 打印与顺序不确定性
    // ==========================================
    // 如果集合的元素实现了 `Debug`，集合自身就会派生 `Debug`。
    // 注意：打印出的顺序是无序散列的，不能假设它是按大小排序的。
    println!("A: {:?}", a);
    println!("B: {:?}", b);

    // ==========================================
    // 4. 四大集合代数运算 (Set Operations)
    // ==========================================
    // 此时两个集合的状态：
    // a = {1, 2, 3, 4}
    // b = {2, 3, 4, 5}

    // ① 并集 (Union)：A ∪ B = 包含两个集合中所有的唯一样本
    // 【惰性迭代器慢动作】：
    // `a.union(&b)` 只是一个迭代器，它产出的是对原始集合元素的借用引用 `&i32`。
    // 只有在调用 `.collect::<Vec<&i32>>()` 时，才会在堆上分配空间收集结果。
    println!("Union: {:?}", a.union(&b).collect::<Vec<&i32>>());

    // ② 差集 (Difference)：A \ B = 只在 A 中存在、但在 B 中不存在的元素
    // 只有 1 符合条件，输出 [1]
    // 高频使用的场景：过滤掉集合 B 中的元素，保留集合 A 中独有的元素。
    println!("Difference: {:?}", a.difference(&b).collect::<Vec<&i32>>());

    // ③ 交集 (Intersection)：A ∩ B = 同时存在于 A 和 B 中的元素
    // 包含 2, 3, 4，输出顺序任意
    println!("Intersection: {:?}", a.intersection(&b).collect::<Vec<&i32>>());

    // ④ 对称差 (Symmetric Difference)：A △ B = 在 A 或 B 中出现、但不同时在两者中出现的元素
    // 实际上就是 (A ∪ B) \ (A ∩ B)，只剩 1 和 5
    println!("Symmetric Difference: {:?}",
             a.symmetric_difference(&b).collect::<Vec<&i32>>());
}