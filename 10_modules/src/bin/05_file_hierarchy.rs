// 声明外部模块 my，编译器会自动去 src/my.rs 或 src/my/mod.rs 中提取代码并填充于此
mod my;

fn function() {
    println!("called `function()`");
}

fn main() {
    // 1. 调用本文件定义的同名函数
    function();

    // 2. 调用 my 模块文件 (src/my.rs) 中公开的函数
    my::function();

    // 3. 调用 my 模块内的间接访问方法
    my::indirect_access();

    // 4. 访问拆分到子文件 (src/my/nested.rs) 中的公共函数
    my::nested::function();

    // =========================================================================
    // 编译报错验证练习（取消注释可触发编译器报错）
    // =========================================================================

    // 报错：inaccessible 模块在 my.rs 中未声明为 pub mod，故外界不可访问
    // my::inaccessible::public_function();
}