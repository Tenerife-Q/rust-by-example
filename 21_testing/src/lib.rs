// 【核心机制精读总结】
// 1. 文档注释属性宏：`///` 语法糖在词法分析阶段会被转换为 `#[doc = "..."]`。
// 2. 隔离编译上下文：每个 markdown 代码块都被 rustdoc 当作一个独立的 crate 编译。
// 3. 隐式展开机制：自动注入 main 函数与 crate 导入，利用 `# ` 控制 AST 生成但不输出到最终 HTML。

// ---------------------------------------------------------
// 工业界文档测试三段式范式：
// 1. 摘要行 (Summary)：第一行必须是简明扼要的功能描述。
// 2. 详细描述 (Details)：空一行后，补充底层逻辑、前置条件或性能复杂度。
// 3. 示例模块 (Examples)：使用 `# Examples` 标题，后接包含断言的 Markdown 代码块。
// ---------------------------------------------------------

/// 计算两个 32 位有符号整数的和。
/// 
/// 该函数执行标准的算术加法。若发生整数溢出（Integer Overflow），
/// 在 Debug 构建模式下会触发 Panic，在 Release 构建模式下会执行二进制补码环绕（Two's complement wrapping）。
/// 
/// # Examples
/// 
/// ```rust
/// // 1. 隐式导入：rustdoc 会自动生成 `extern crate ch21_testing;`
/// // 2. 隐式函数：rustdoc 会自动将以下代码包裹入隐藏的 `fn main() { ... }` 中。
/// 
/// let result = ch21_testing::add(2, 3);
/// 
/// // 3. 契约验证：必须包含 assert_eq! 等断言机制，确保文档不仅可编译，且逻辑正确。
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}


/// 执行两数相除。
/// 
/// # Panics
/// 
/// 若分母 `b` 等于 0，该函数将引发不可恢复的线程恐慌（Thread Panic）。
/// 
/// # Examples
/// 
/// 常规用法的断言验证：
/// 
/// ```rust
/// let result = ch21_testing::div(10, 2);
/// assert_eq!(result, 5);
/// ```
/// 
/// 针对触发恐慌路径的契约验证（利用属性标记规避测试失败）：
/// 
/// ```rust,should_panic
/// // 存在 `should_panic` 标记，表明 rustdoc 期望该进程以崩溃状态退出。
/// ch21_testing::div(10, 0);
/// ```
pub fn div(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Divide-by-zero error");
    }
    a / b
}