// ch08_flow_control/src/bin/08_match.rs
//! 8.5 match 模式匹配基础精读

fn main() {
    let number = 13;

    println!("Tell me about {}", number);

    // match 是一个表达式，每个分支必须处理可能的取值
    match number {
        // 1. 匹配单个具体值
        1 => println!("One!"),

        // 2. 使用 | 匹配多个值
        2 | 3 | 5 | 7 | 11 | 13 => println!("This is a prime"),

        // 3. 使用 ..= 匹配闭区间范围 (14 到 19)
        14..=19 => println!("A teen"),

        // 4. 通配符 _ 覆盖剩余所有可能的值
        _ => println!("Ain't special"),
    }

    // ----------------------------------------------------
    // match 作为表达式返回值
    // ----------------------------------------------------
    let boolean = true;

    // match 的所有分支必须返回相同类型的数据（此处均为 i32）
    let binary = match boolean {
        false => 0,
        true => 1,
    };

    println!("{} -> {}", boolean, binary);

    // ----------------------------------------------------
    // 【动手实验】：体验编译器的穷尽性检查（Exhaustiveness）
    // 请尝试把下面 match 中的 None 分支注释掉，运行 cargo check 观察报错！
    // ----------------------------------------------------
    let maybe_number: Option<i32> = Some(42);

    let result_msg = match maybe_number {
        Some(val) => format!("Found value: {}", val),
        None => String::from("Nothing found"),
    };

    println!("{}", result_msg);
}