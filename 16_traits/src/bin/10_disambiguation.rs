// src/bin/10_disambiguation.rs

trait UsernameWidget {
    // 从此小部件中获取选定的用户名
    fn get(&self) -> String;
}

trait AgeWidget {
    // 从此小部件中获取选定的年龄
    fn get(&self) -> u8;
}

// 一个同时包含 UsernameWidget 和 AgeWidget 的表单结构体
struct Form {
    username: String,
    age: u8,
}

impl UsernameWidget for Form {
    fn get(&self) -> String {
        self.username.clone()
    }
}

impl AgeWidget for Form {
    fn get(&self) -> u8 {
        self.age
    }
}

fn main() {
    let form = Form {
        username: "rustacean".to_owned(),
        age: 28,
    };

    // 【编译错误】：
    // 如果取消下面这行代码的注释，将会报错提示“multiple `get` found”，
    // 因为存在多个同名方法，编译器无法自动判定你想调用哪一个。
    // println!("{}", form.get());

    // 【完全限定语法（Fully Qualified Syntax）】：
    // 语法格式：`<Type as Trait>::function_name(&receiver)`
    // 通过显式指定类型与特征的绑定，彻底消除重叠带来的歧义。
    let username = <Form as UsernameWidget>::get(&form);
    assert_eq!("rustacean".to_owned(), username);
    println!("Username: {}", username);

    let age = <Form as AgeWidget>::get(&form);
    assert_eq!(28, age);
    println!("Age: {}", age);
}