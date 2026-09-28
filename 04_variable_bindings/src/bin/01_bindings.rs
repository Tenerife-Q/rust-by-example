// 文件位置: ch04_variable_bindings/src/bin/01_bindings.rs
// 调试命令: cargo run -p ch04_variable_bindings --bin 01_bindings

fn main() {
    // -----------------------------------------------------------------
    // 1. 类型标注与后缀字面量 (Type Annotation & Suffix Literals)
    // -----------------------------------------------------------------
    // 通过 1u32 字面量后缀直接指定类型，编译器推导 an_integer 类型为 u32
    let an_integer = 1u32;
    let a_boolean = true;
    
    // () 是单元类型 (Unit Type)，也是单元值 (Unit Value)
    // 底层特点：ZST (Zero Sized Type)，占用 0 字节内存空间
    let unit = ();

    // -----------------------------------------------------------------
    // 2. 栈内存复制 (Copy Semantics)
    // -----------------------------------------------------------------
    // u32 实现了 Copy trait。此处执行的是栈上的逐比特拷贝 (Bitwise Copy)。
    // 赋值后，an_integer 和 copied_integer 互不影响且均有效。
    let copied_integer = an_integer;

    println!("An integer: {}", copied_integer);
    println!("A boolean: {}", a_boolean);
    println!("Meet the unit value: {:?}", unit); // Unit 类型实现了 Debug 特性

    // -----------------------------------------------------------------
    // 3. 编译器警告与下划线静音策略 (Unused Variable Warnings)
    // -----------------------------------------------------------------
    // 以 `_` 开头的变量名，编译器会认可“故意暂不使用”并关闭未使用警告
    let _unused_variable = 3u32;

    // 故意留一个不加下划线的未使用变量，用于触发编译警告观察
    let noisy_unused_variable = 2u32;

    // 内存大小验证（拓展底层认知）
    println!("--- 内存大小验证 ---");
    println!("size of u32: {} bytes", std::mem::size_of::<u32>());
    println!("size of ():  {} bytes", std::mem::size_of::<()>());
}

/*
### 二、 第 01 节精读：`4.0 Variable Bindings`

#### 1. 核心知识点与重要性筛查

1. **`let` 关键字与“绑定”概念（★★★★★）**：
* Rust 中不说“创建变量”，而说“**变量绑定 (Variable Binding)**”。
* 底层含义：将一个值（或内存地址）与一个标识符（名称）绑定在一起。


2. **静态强类型与类型推导（★★★★★）**：
* Rust 是**静态类型语言**，所有变量类型必须在编译期确定。
* 显式标注：`let x: u32 = 1;`
* 上下文推导：`let x = 1u32;` 或 `let x = 1;`（默认推导为 `i32`）。


3. **原生 Copy 语意（★★★★☆）**：
* 标量类型（整数、布尔、字符、`()` 单元类型等）默认实现 `Copy` 特性。
* `let copied_integer = an_integer;` 发生的是**栈内存上的按位复制 (Bitwise Copy)**，原变量 `an_integer` 依然有效。




4. **未使用的变量（Unused Variables）与 `_` 前缀（★★★☆☆）**：
* Rust 编译器追求零未定义行为和干净的代码。未使用的绑定默认抛出 `unused_variables` 警告。
* 解决方法：变量名加上划线前缀，如 `let _unused_variable = 3u32;`。





#### 2. 底层规则与编译器机制剖析

* **为什么叫“绑定”而非“赋值”？**
在 C/C++ 中，`int x = 5;` 意味着在内存中开辟一块空间叫 `x` 并放入 `5`。在 Rust 中，`let x = 5;` 
是把字面量 `5`（放在栈上或编译期常量区）绑定到了名字 `x` 上。
这为后续的所有权转移 (Move) 机制打下了语义基础。

* **`()` Unit 类型 (单元类型/零大小类型 ZST)**：
`let unit = ();` 对应类型也是 `()`。
它不占用任何栈内存大小（`std::mem::size_of::<()>() == 0`），
主要用于函数不返回值时的隐式返回，或在范型中占位。


* **`_` (纯下划线) vs `_var` (带前缀变量)**：
* `let _ = val;`：完全忽略值，**立即丢弃 (Drop)** 绑定，不绑定任何名称。
* `let _x = val;`：将值绑定到名称 `_x` 上（**延迟到作用域结束才 Drop**），但告诉编译器**静音“未使用变量”警告**。



##### 步骤 B：思考题（动手试一试）

如果我们将 `let _x = 5;` 换成 `let _ = 5;`，它们在 Rust 编译器内部的处理机制有什么本质区别？

* *提示*：对于 `u32` 这种简单 Copy 类型它们看起来效果一样；
但如果是拥有资源的所有权类型（比如后续会学到的非 Copy 类型，或需要析构的类型），
`let _ = ...` 会**立即**释放资源，而 `let _x = ...` 会把资源绑定给 `_x` 并留存到**当前作用域结束**。
*/