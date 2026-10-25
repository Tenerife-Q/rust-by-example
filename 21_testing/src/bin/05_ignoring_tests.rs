// 【核心机制精读总结】
// 1. #[ignore] 属性：在保留类型安全（Type Safety）和编译期验证的前提下，将测试移出默认调度队列。
// 2. 双层参数传递：`cargo test -- --ignored` 中的 `--` 作为终止符（Separator），指示 Cargo 将后面的参数原封不动地透传给底层编译出的 Test Binary。

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    // 常规测试，默认调度执行
    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }

    // 常规测试，默认调度执行
    #[test]
    fn test_add_hundred() {
        assert_eq!(add(100, 2), 102);
        assert_eq!(add(2, 100), 102);
    }

    // 【底层执行流程解密：描述符元数据标记】
    // 编译器会生成类似如下的结构：
    // TestDesc {
    //     name: "tests::ignored_test",
    //     ignore: true,              // <-- #[ignore] 将此位拉高 (Set to true)
    //     should_panic: No,
    //     testfn: StaticTestFn(|| ...),
    // }
    #[test]
    #[ignore] // 注意顺序，通常放置于 #[test] 之后
    fn ignored_test() {
        // 虽然这段代码默认不执行，但如果你在这里写了错别字（如 `assert_ek!`），
        // 编译器在 `cargo build` 阶段依然会精准报错，防止了代码腐烂。
        assert_eq!(add(0, 0), 0);
    }
}

fn main() {
    println!("Please run `cargo test --bin 05_ignoring_tests` to execute the tests.");
}

// # 注意中间的 `--`。前面的参数是 Cargo 的，后面的 `--ignored` 是直接传给二进制测试程序的。
// # 也可以使用 `cargo test --bin 05_ignoring_tests -- --include-ignored` 来同时运行两类测试。
// cargo test -p ch21_testing --bin 05_ignoring_tests -- --ignored