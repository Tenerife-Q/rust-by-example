// 11_crates/src/lib.rs

/// 共有函数（Public Function）：
/// 使用 `pub` 关键字修饰，表示该函数对外部链接此 Crate 的代码完全可见并可调用。
pub fn public_function() {
    println!("called rary's `public_function()`");
}

/// 私有函数（Private Function）：
/// 未使用 `pub` 修饰，默认可见性仅限于当前 Crate 内部。
/// 外部项目试图调用 `rary::private_function()` 时，编译器会报 E0603 错误（私有项不可见）。
fn private_function() {
    println!("called rary's `private_function()`");
}

/// 间接访问函数：
/// 虽然 `private_function` 对外部不可见，但本 Crate 内部的 `indirect_access` 属于“自己人”，
/// 可以正常调用私有函数。外部通过调用这个共有函数，实现了对私有逻辑的间接访问。
pub fn indirect_access() {
    print!("called rary's `indirect_access()`, that\n> ");
    private_function();
}