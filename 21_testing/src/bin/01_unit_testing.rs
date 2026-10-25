// 【核心机制精读总结】
// 1. cfg(test) 属性：仅当 rustc 接收到 --test 标志时，下方的模块才会被解析进入 AST。
// 2. #[test] 属性：由 rustc 内置的 test 预定属性宏，负责将目标函数注册到全局的测试函数指针数组中。
// 3. 可见性穿透：子模块 `mod tests` 通过 `use super::*;` 突破父模块的私有性边界。

// 定义于默认命名空间下的公开函数
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// 定义一个私有函数，模拟带有内部逻辑缺陷的代码。
// `#[allow(dead_code)]` 用于抑制编译器静态分析阶段的死代码警告（Linter Warning），
// 因为该函数在非 `--test` 编译目标下完全未被外部调用。
#[allow(dead_code)]
fn bad_add(a: i32, b: i32) -> i32 {
    a - b // 逻辑错误，用于在测试中触发断言失败
}

// 【底层执行流程解密：条件编译】
// 当执行 cargo build 时，AST 降级到 HIR（High-Level Intermediate Representation）之前，
// rustc 会检测到 cfg(test) 评估为 false，此 mod 节点及其所有子节点将被直接丢弃（Pruned）。
// 这保证了二进制文件完全不包含测试逻辑的指令段。
#[cfg(test)]
mod tests {
    // 导入外部作用域（外层模块）的所有符号。
    // 这是一种惯用语法（Idiom），使测试代码能透明地访问待测试的私有接口（如 bad_add）。
    use super::*;

    // 【底层执行流程解密：Test Harness 注册】
    // #[test] 会指示 rustc 将 test_add 函数签名转换为 `fn() -> ()` 并包装入一个 `TestDescAndFn` 结构体中。
    #[test]
    fn test_add() {
        // 【底层执行流程解密：宏展开与 Panic 触发】
        // assert_eq!(add(1, 2), 3) 宏大致会脱糖（Desugar）为：
        // match (&add(1, 2), &3) {
        //     (left_val, right_val) => {
        //         if !(*left_val == *right_val) {
        //             core::panicking::assert_failed(...); // 触发线程级别的 Panic
        //         }
        //     }
        // }
        assert_eq!(add(1, 2), 3);
    }

    #[test]
    fn test_bad_add() {
        // 此处的断言将会失败。
        // 请注意，尽管 bad_add 是外层模块的私有（private）函数，
        // 在子模块 mod tests 中依然拥有完整的可见性（Visibility），可以直接被调用验证。
        assert_eq!(bad_add(1, 2), 3);
    }
}

// 占位 main，使 `cargo run` 不报错。测试核心在 `cargo test`。
fn main() {
    println!("Please run `cargo test --bin 01_unit_testing` to execute the tests.");
}