// 顶级作用域函数
fn function() {
    println!("called `function()`");
}

// 顶级作用域模块 cool
mod cool {
    pub fn function() {
        println!("called `cool::function()`");
    }
}

// 声明主模块 my
mod my {
    // my 模块内部的同名私有函数
    fn function() {
        println!("called `my::function()`");
    }

    // my 模块内部的子模块 cool
    mod cool {
        pub fn function() {
            println!("called `my::cool::function()`");
        }
    }

    pub fn indirect_call() {
        print!("called `my::indirect_call()`, that\n> ");

        // 1. self 指向当前模块（my）作用域
        // self::function() 与直接调用 function() 效果一致，均指向 my::function
        self::function();
        function();

        // 2. 使用 self 访问 my 模块内部的子模块 cool
        self::cool::function();

        // 3. super 指向直接父作用域（即顶级 crate 根作用域）
        // 调用顶级定义的 function()
        super::function();

        // 4. 使用绝对路径 crate:: 访问顶层 cool 模块中的函数
        {
            use crate::cool::function as root_function;
            root_function();
        }
    }
}

fn main() {
    // 触发间接调用测试
    my::indirect_call();
}