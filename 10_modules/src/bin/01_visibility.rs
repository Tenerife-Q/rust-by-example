// 顶级作用域函数
fn function() {
    println!("called `function()`");
}

// 模块定义：my_mod
mod my_mod {
    // 模块内的项默认是私有（private）的
    fn private_function() {
        println!("called `my_mod::private_function()`");
    }

    // 使用 `pub` 关键字修饰，覆盖默认的私有可见性
    pub fn function() {
        println!("called `my_mod::function()`");
    }

    // 模块内部项可以自由访问同一模块内的其他项（哪怕是私有的）
    pub fn indirect_access() {
        print!("called `my_mod::indirect_access()`, that\n> ");
        private_function();
    }

    // 模块可以进行嵌套
    pub mod nested {
        pub fn function() {
            println!("called `my_mod::nested::function()`");
        }

        #[allow(dead_code)]
        fn private_function() {
            println!("called `my_mod::nested::private_function()`");
        }

        // 使用 `pub(in path)` 语法声明的项仅在指定路径内可见
        // 注意：path 必须是当前模块的祖先/父级模块
        pub(in crate::my_mod) fn public_function_in_my_mod() {
            print!("called `my_mod::nested::public_function_in_my_mod()`, that\n> ");
            public_function_in_nested();
        }

        // 使用 `pub(self)` 语法声明的项仅在当前模块可见
        // 这与留效为默认私有（不加 pub）完全一致
        pub(self) fn public_function_in_nested() {
            println!("called `my_mod::nested::public_function_in_nested()`");
        }

        // 使用 `pub(super)` 语法声明的项仅在直接父模块（super）中可见
        pub(super) fn public_function_in_super_mod() {
            println!("called `my_mod::nested::public_function_in_super_mod()`");
        }
    }

    pub fn call_public_function_in_my_mod() {
        print!("called `my_mod::call_public_function_in_my_mod()`, that\n> ");
        nested::public_function_in_my_mod();
        print!("> ");
        nested::public_function_in_super_mod();
    }

    // `pub(crate)` 使得该项在当前 Crate 内部的任何位置可见
    pub(crate) fn public_function_in_crate() {
        println!("called `my_mod::public_function_in_crate()`");
    }

    // 嵌套的私有模块
    mod private_nested {
        #[allow(dead_code)]
        pub fn function() {
            println!("called `my_mod::private_nested::function()`");
        }

        // 即使子项声明为 pub(crate)，受限于其父模块 private_nested 是私有的，
        // 外部也无法越过私有父模块直接访问它。
        #[allow(dead_code)]
        pub(crate) fn restricted_function() {
            println!("called `my_mod::private_nested::restricted_function()`");
        }
    }
}

fn main() {
    // 1. 同名项的消除歧义（Disambiguation）：消除顶级 function 与 my_mod::function 的歧义
    function();
    my_mod::function();

    // 2. 访问公共项与间接访问私有项
    my_mod::indirect_access();
    my_mod::nested::function();
    my_mod::call_public_function_in_my_mod();

    // 3. 访问 pub(crate) 项：可在同一个 Crate 内的任意地方调用
    my_mod::public_function_in_crate();

    // =========================================================================
    // 编译器限制验证与报错分析（反向调试练习）
    // =========================================================================

    // 报错场景 1：尝试直接调用受受限路径 pub(in crate::my_mod) 保护的函数
    // my_mod::nested::public_function_in_my_mod();
    // 编译报错：function `public_function_in_my_mod` is private

    // 报错场景 2：尝试直接访问模块私有函数
    // my_mod::private_function();
    // 编译报错：function `private_function` is private

    // 报错场景 3：尝试访问嵌套模块内的私有函数
    // my_mod::nested::private_function();
    // 编译报错：function `private_function` is private

    // 报错场景 4：尝试访问私有嵌套模块内的公共函数
    // my_mod::private_nested::function();
    // 编译报错：module `private_nested` is private

    // 报错场景 5：尝试访问私有嵌套模块内的 pub(crate) 函数
    // my_mod::private_nested::restricted_function();
    // 编译报错：module `private_nested` is private
}