fn main() {
    // 基础打印
    println!("Hello World!");

    // !代表宏调用，println!是一个宏，宏不是函数，宏可以在编译时生成代码，而函数是在运行时执行的
    // 宏调用时，Rust会在编译时展开宏，而不是在运行时

    // 可以在这里尝试多打印几行
    println!("I'm a Rustacean!");
}