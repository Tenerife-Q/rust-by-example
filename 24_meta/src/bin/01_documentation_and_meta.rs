// ==============================================================================
// 【核心机制精读总结：Documentation Engine & Doc Attributes】
// 本模块展示 rustdoc 编译器前端对 AST 注解的解析逻辑，以及文档测试代码生成契约。
// ==============================================================================

// 【模块级元数据属性脱糖】：
// 以下属性在 AST 生成阶段脱糖为：#![doc(html_playground_url = "...")]
#![doc(html_playground_url = "https://play.rust-lang.org/")]

/// `Person` 核心实体描述符。
///
/// 此结构体脱糖为：`#[doc = "Person 核心实体描述符。"]`
/// 演示了私有字段与公共构造器的封装不变量。
#[derive(Debug, PartialEq)]
pub struct Person {
    /// 实体名称（私有字段，外部包不可见）
    name: String,
}

impl Person {
    /// 创建并初始化一个 `Person` 实例。
    ///
    /// # Examples
    ///
    /// 下方代码块受 `cargo test --doc` 严格监管。
    /// rustdoc 会自动将其提取并编译为一个独立的二进制测试用例执行：
    /// ```
    /// // 导入当前作用域中的符号（在合成的 main 函数中）
    /// let person_name = "Ferris";
    /// assert_eq!(person_name.len(), 6);
    /// ```
    pub fn new(name: &str) -> Person {
        Person {
            name: name.to_string(),
        }
    }

    /// 向标准输出打印问候语。
    ///
    /// # Intra-doc links（文档内超链接）
    /// 支持直接在 Markdown 中索引符号：[`Person::name`] 会在 HTML 中解析为精确的 DOM 锚点。
    pub fn hello(&self) {
        println!("Hello, {}!", self.name);
    }
}

// ------------------------------------------------------------------------------
// 2. Doc Attributes (控制 rustdoc 前端输出与门面模式)
// ------------------------------------------------------------------------------

mod internal_engine {
    /// 内部驱动引擎（用于展示 doc inline 特性）
    pub struct CoreEngine;
}

// 【内联展开】：使 `CoreEngine` 直接在根文档渲染，而非显示为一个跳转链接
#[doc(inline)]
pub use internal_engine::CoreEngine;

// 【完全隐藏】：隐藏过程宏或内部使用的极度危险符号，防止污染 API 索引
#[doc(hidden)]
pub fn __runtime_internal_assertion() -> bool {
    true
}

fn main() {
    // 业务逻辑执行
    let john = Person::new("John");
    john.hello();

    // 验证隐藏与内联模块的可用性
    let _engine = CoreEngine;
    assert!(__runtime_internal_assertion());
    println!("Meta verification and internal executions passed!");
}