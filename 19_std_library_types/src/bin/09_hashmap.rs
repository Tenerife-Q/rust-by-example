// ch19_std_library_types/src/bin/09_hashmap.rs

use std::collections::HashMap;

// 一个简单的电话应答匹配函数
fn call(number: &str) -> &str {
    match number {
        "798-1364" => "We're sorry, the call cannot be completed as dialed. \
                       Please hang up and try again.",
        "645-7689" => "Hello, this is Mr. Awesome's Pizza. My name is Fred. \
                       What can I get for you today?",
        _ => "Hi! Who is this again?",
    }
}

fn main() {
    // ==========================================
    // 1. 初始化哈希表
    // ==========================================
    // 创建一个空的哈希表。在实际工业界已知容量时推荐使用 `with_capacity` 避免动态扩容。
    let mut contacts = HashMap::new();

    // ==========================================
    // 2. 插入键值对 (Insert)
    // ==========================================
    // 这里的 Key 和 Value 都是 &'static str（字符串字面量切片）
    contacts.insert("Daniel", "798-1364");
    contacts.insert("Ashley", "645-7689");
    contacts.insert("Katie", "435-8291");
    contacts.insert("Robert", "956-1745");

    // ==========================================
    // 3. 安全查询：返回 Option<&V>
    // ==========================================
    // 【底层微观慢动作】：
    // `contacts.get(&"Daniel")`:
    // 1. 查找不会夺走 Key 的所有权，只传入引用。
    // 2. 找到返回 `Some(&"798-1364")`，找不到返回 `None`。
    // 3. 这里的 `Some(&number)` 模式匹配，将引用的外皮脱去，使 `number` 类型直接为 `&str`。
    match contacts.get(&"Daniel") {
        Some(&number) => println!("Calling Daniel: {}", call(number)),
        _ => println!("Don't have Daniel's number."),
    }

    // ==========================================
    // 4. 覆盖插入与返回值机制
    // ==========================================
    // 【底层原理】：
    // `HashMap::insert()` 的返回值也是一个 `Option<V>`：
    // - 如果插入的是全新的 Key，返回 `None`；
    // - 如果 Key 已经存在，底层会用新 Value 替换旧 Value，并把【被替换出来的旧 Value】包装成 `Some(old_value)` 返回！
    let old_daniel = contacts.insert("Daniel", "164-6743");
    println!("Replaced Daniel's number: {:?}", old_daniel);

    match contacts.get(&"Ashley") {
        Some(&number) => println!("Calling Ashley: {}", call(number)),
        _ => println!("Don't have Ashley's number."),
    }

    // ==========================================
    // 5. 键值对删除 (Remove)
    // ==========================================
    // 移除指定 Key 及其关联的 Value，同样返回 Option<V>（被移除的旧值）
    let old_ashley = contacts.remove(&"Ashley");
    println!("Removed Ashley's number: {:?}", old_ashley);

    // ==========================================
    // 6. 遍历迭代器 (Arbitrary Order Iteration)
    // ==========================================
    // 【核心机制】：
    // `contacts.iter()` 产生一个借用迭代器，产出 `(&Key, &Value)` 元组。
    // 注意：输出顺序是完全任意且不确定的（由 SipHash 随机种子与底层桶的分布决定）！
    for (contact, &number) in contacts.iter() {
        println!("Calling {}: {}", contact, call(number));
    }
}