// 【核心机制精读总结】
// 1. 独立 Crate 作用域：当前文件是一个绝对独立的 Binary Crate。
// 2. 外部可见性验证：必须通过项目名（ch21_testing）作为外部引用进行调用，验证 pub 访问修饰符。

// 导入同级目录下的公共子模块。
// rustc 的模块解析器会在文件系统的 tests/common/mod.rs 或 tests/common.rs 中寻找相应的 AST 源码。
mod common;

// 【底层执行流程解密：集成测试 Harness 构建】
// 编译器同样会为这里的 #[test] 注入隐藏的 fn main() 和运行时解包器。
// 不同于单元测试，这里的异常崩溃（Unwinding）仅波及当前的独立进程，
// 不会对其他集成测试文件（如果有的话）的执行链路造成干扰。
#[test]
fn test_add() {
    // 调用公共模块进行测试夹具的初始化
    common::setup();
    
    // 【可见性边界验证】
    // 注意：我们无法通过 `super::add` 甚至 `crate::add` 调用它。
    // 我们必须像第三方用户在 Cargo.toml 中引入依赖后一样，使用包的完全限定名。
    // 若 src/lib.rs 中的 fn add 缺少 `pub` 关键字，此处将抛出 E0603 (Function is private) 编译错误。
    assert_eq!(ch21_testing::add(3, 2), 5);
}