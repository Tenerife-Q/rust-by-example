// 声明嵌套模块 deeply::nested
mod deeply {
    pub mod nested {
        pub fn function() {
            println!("called `deeply::nested::function()`");
        }
    }
}

// 声明模块 cool，使用 pub use 重导出外部项
mod cool {
    // 使用 pub use 将 deeply::nested::function 重导出为 cool::function
    pub use crate::deeply::nested::function;
}

// 使用 as 关键字将长路径重命名为 other_function
use deeply::nested::function as other_function;

fn function() {
    println!("called `function()`");
}

fn main() {
    // 1. 通过 as 赋予的别名调用函数
    other_function();

    println!("Entering block");
    {
        // 2. 局部作用域与遮蔽（Shadowing）
        // 在该代码块内部，use crate::deeply::nested::function 会遮蔽外部的顶层 function()
        use crate::deeply::nested::function;

        // 此处调用的将是 deeply::nested::function()
        function();
    }
    println!("Leaving block");

    // 3. 离开代码块后，局部遮蔽失效，调用的依然是顶层定义的 function()
    function();

    // 4. 调用通过 pub use 重导出的项
    cool::function();
}