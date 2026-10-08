// 11_crates/src/bin/11_2_using_a_library.rs

// 在 Rust 2015 Edition 中，需要显式声明外部 crate 链接：
// extern crate rary; // 在 Rust 2018/2021 Edition 中可直接省略

fn main() {
    // 1. 调用 rary 库中暴露的共有函数 (Public Function)
    // 语法形式：<crate_name>::<function_name>()
    rary::public_function(); // 正常编译并运行

    // 2. 尝试直接调用 rary 库中的私有函数 (Private Function)
    // 编译错误示例！私有函数对于外部 crate 是不可见且禁止访问的。
    // 如果取消下行代码的注释，编译器将抛出：error[E0603]: function `private_function` is private
    // rary::private_function();

    // 3. 调用库中的共有间接访问接口
    // indirect_access 是 pub 的，但其内部实现会调用私有函数 private_function。
    // 这属于合规的公开接口封装。
    rary::indirect_access(); // 正常编译并运行
}