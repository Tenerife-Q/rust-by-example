// 公共函数：可被外部通过 my::nested::function() 访问
pub fn function() {
    println!("called `my::nested::function()`");
}

// 私有函数：仅在 my::nested 模块内部可见
#[allow(dead_code)]
fn private_function() {
    println!("called `my::nested::private_function()`");
}