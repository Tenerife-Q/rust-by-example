// 声明子模块：编译器会在 src/my/ 目录下查找对应的 inaccessible.rs 与 nested.rs 文件
mod inaccessible;// 私有子模块：只能在 my.rs 内部访问，外部无法访问
pub mod nested;// 公共子模块：外部可通过 my::nested 访问

// 公共函数：外部可通过 my::function() 访问
pub fn function() {
    println!("called `my::function()`");
}

// 私有函数：仅在 my.rs 及其子模块内可见
fn private_function() {
    println!("called `my::private_function()`");
}

// 公共函数：内部间接调用同文件中的私有函数
pub fn indirect_access() {
    print!("called `my::indirect_access()`, that\n> ");
    private_function();
}