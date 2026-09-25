// 1. 基础结构体：自动派生 Debug
#[derive(Debug)]
struct Structure(i32);

// 2. 嵌套结构体：内部的所有类型都必须实现 Debug
#[derive(Debug)]
struct Deep(Structure);

// 3. 带字段名的结构体（实际项目最常见）
#[derive(Debug)]
struct Person<'a> {
    name: &'a str,
    age: u8,
}

fn main() {
    // 基础打印：标准库类型（如 i32, &str）默认都实现了 Debug
    println!("{:?} months in a year.", 12); // 输出: 12 months in a year.

    // 打印自定义结构体
    println!("Now {:?} will print!", Structure(3)); // 输出: Structure(3)
    println!("Deep struct: {:?}", Deep(Structure(7))); // 输出: Deep(Structure(7))

    let peter = Person { name: "Peter", age: 27 };

    // 普通 Debug 打印（单行紧凑）
    println!("Compact1: {:?}", peter);
    println!("Compact2: {:?}", Deep(Structure(7)));
    println!("Compact3: {:?}", (peter.name, Structure(7)));

    // 美化 Debug 打印（多行缩进，适合调试复杂 JSON/数据库模型/复杂结构体）
    println!("Pretty1:\n{:#?}", peter);
    println!("Pretty2:\n{:#?}", Deep(Structure(7)));
}