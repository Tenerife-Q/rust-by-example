// 【核心机制精读总结】
// 1. Dev-dependencies 边界：外部 crate `pretty_assertions` 在此处被合法引用，但若移出 `cfg(test)` 外部将导致编译失败。
// 2. 宏名称遮蔽（Macro Shadowing）：利用作用域解析优先级，劫持标准的断言宏。

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // 【底层执行流程解密：AST 名称绑定覆盖】
    // 默认情况下，上下文中存在 `std::prelude::v1::assert_eq`。
    // 此处的 `use` 声明在当前词法作用域 (`mod tests`) 中创建了一个新的同名符号绑定。
    // 当遇到 `assert_eq!` 调用时，编译器的宏展开器（Macro Expander）会优先命中该显式绑定。
    // 注意：由于此导入处于 cfg(test) 模块内，它完全遵守了 dev-dependencies 的隔离契约。
    use pretty_assertions::assert_eq; 

    #[test]
    fn test_add() {
        // 这里的 assert_eq! 已经被替换为 pretty_assertions 提供的版本。
        assert_eq!(add(2, 3), 5);
    }
    
    
    // 【工业界调试范例：高亮内存状态差异】
    // 若你想直观体验 pretty_assertions 的威力，可以取消下面代码的注释。
    // 标准库的宏只能打印枯燥的结构体 Debug 输出，
    // 而 pretty_assertions 会在控制台中生成基于 ANSI 转义序列的高亮 Diff，
    // 精准对比内存中 left 和 right 两个大型结构体的字节级差异。
    #[test]
    #[should_panic]
    fn test_add_fail_demo() {
        assert_eq!(add(2, 3), 99); 
    }
    
}

fn main() {
    println!("Please run `cargo test --bin 08_dev_dependencies` to execute the tests.");
}