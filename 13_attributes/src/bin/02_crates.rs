// 13.2 Crate 级属性 (crate_type & crate_name)
// 注意：在使用 Cargo 时，Cargo 会强制管理 `--crate-name` 与 `--crate-type`。
// 如果代码中的 `#![crate_name]` 与 Cargo 指定的 bin 文件名不一致，会导致编译报错。
// 因此在 Cargo 项目中，通常注释掉这两个属性，或直接在 Cargo.toml 中配置。

// #![crate_type = "lib"]
// #![crate_name = "rary"]

// 公有函数：可被外部访问
pub fn public_function() {
    println!("called rary's `public_function()`");
}

// 私有函数：仅在当前 crate 内部可见
fn private_function() {
    println!("called rary's `private_function()`");
}

// 间接访问私有函数的公有接口
pub fn indirect_access() {
    print!("called rary's `indirect_access()`, that\n> ");
    private_function();
}

// 为满足 Cargo bin target 的要求，添加 main 入口
fn main() {
    public_function();
    indirect_access();
}