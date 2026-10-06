// 9.3.6 Examples in std 标准库闭包应用
// 深度剖析：Iterator::any、Iterator::find 与 Iterator::position 的闭包实战及引用类型推导

// ============================================================================
// 【核心理论与解引用规则】
//
// 1. Iterator::any:
//    - 检查迭代器中是否有任意元素满足闭包条件（短路求值）。
//    - 闭包接收类型为 `Self::Item`。
//
// 2. Iterator::find:
//    - 查找第一个满足条件的元素，返回 Option<Self::Item>。
//    - 闭包接收类型为 `&Self::Item`（比 Item 多一层引用！）。
//    - iter() 生成 &i32 -> find 接收 &&i32 (解引用写作 |&&x|)
//    - into_iter() 生成 i32 -> find 接收 &i32 (解引用写作 |&x|)
//
// 3. Iterator::position:
//    - 查找第一个满足条件的元素的下标，返回 Option<usize>。
// ============================================================================

fn main() {
    // -------------------------------------------------------------------------
    // 1. Iterator::any 实战
    // -------------------------------------------------------------------------
    let vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];

    // iter() 产生 &i32，any 接收 &i32，解引用匹配 |&x|
    println!("2 in vec1: {}", vec1.iter().any(|&x| x == 2));

    // into_iter() 消耗 vec2 并产生 i32，any 接收 i32
    println!("2 in vec2: {}", vec2.into_iter().any(|x| x == 2));

    // vec1 只是被只读借用，后面依然可以使用
    println!("vec1 len: {}", vec1.len());
    // vec2 的所有权已被 into_iter 转移，若在此使用 vec2 会报错！

    // -------------------------------------------------------------------------
    // 2. Iterator::find 实战
    // -------------------------------------------------------------------------
    let vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];

    let mut iter = vec1.iter();
    let mut into_iter = vec2.into_iter();

    // iter() 的 Item 是 &i32，find 传入 &Item 即 &&i32
    println!("Find 2 in vec1: {:?}", iter.find(|&&x| x == 2));

    // into_iter() 的 Item 是 i32，find 传入 &Item 即 &i32
    println!("Find 2 in vec2: {:?}", into_iter.find(|&x| x == 2));

    // -------------------------------------------------------------------------
    // 3. Iterator::position 查找索引实战
    // -------------------------------------------------------------------------
    let vec = vec![1, 9, 3, 3, 13, 2];

    // 寻找第一个偶数的下标 (2 是偶数，位于下标 5)
    let index_of_first_even = vec.iter().position(|&x| x % 2 == 0);
    assert_eq!(index_of_first_even, Some(5));

    // 寻找第一个负数的下标 (不存在，返回 None)
    let index_of_first_negative = vec.into_iter().position(|x| x < 0);
    assert_eq!(index_of_first_negative, None);

    println!("All std closure examples passed successfully!");
}