use std::fmt;

// 定义一个 Tuple Struct，包裹一个 Vec<i32>
struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // 获取内部包裹的 Vec<i32> 的引用，对于元组结构体，访问第一个元素的方式是 self.0
        // 这里&self.0 是一个不可变引用，表示我们不能修改 self.0 的值
        let vec = &self.0;// self.0 是 Tuple Struct 的第一个元素，这里是 Vec<i32>

        // 1. 先写入左括号 '['，遇到错误用 ? 立即返回
        write!(f, "[")?;

        // 2. 遍历 vec，enumerate() 会同时返回 (index, value)
        // 这里使用 for 循环遍历 vec 中的每个元素
        // vec.iter() 返回一个迭代器，enumerate() 会将每个元素包装成 (index, value) 的元组
        for (count, v) in vec.iter().enumerate() {
            // 除了第一个元素外，其他元素前面都要加逗号和空格
            if count != 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}: ", count)?; // 写入元素的索引
            // 写入元素本身
            write!(f, "{}", v)?;se
        }

        // 3. 最后写入右括号 ']' 并返回（最后一行不加 ? 和分号，直接返回 Result）
        write!(f, "]")
    }
}

/*
    iter() 对集合遍历有三种方式：
    1. iter()：返回集合中元素的不可变引用（&T），仅仅为了打印，查看
    2. iter_mut()：返回集合中元素的可变引用（&mut T），需要修改数组里的元素
    3. into_iter()：返回集合中元素的所有权（T），会消耗集合本身。
    这里使用 iter() 是因为我们只需要读取元素的值，而不需要修改它们，也不需要消耗集合本身。

    vec.iter()产生序列: &1, &2, &3
    vec.iter().enumerate():(0, &1), (1, &2), (2, &3)

    for (index, v) in ... 模式匹配 自动绑定机制
*/

fn main() {
    let v = List(vec![1, 2, 3]);
    println!("{}", v); // 输出: [1, 2, 3]
}