// 即使此处的函数加了 pub，由于 my.rs 中声明该模块时为 `mod inaccessible;`（未加 pub），
// 父模块外部依然无法访问此函数。
#[allow(dead_code)]
pub fn public_function() {
    println!("called `my::inaccessible::public_function()`");
}