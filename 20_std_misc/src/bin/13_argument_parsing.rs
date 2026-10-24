// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：在 C/C++ 中使用 atoi 或 sscanf 解析参数，错误难以追踪。
// 2. 泛型解析黑魔法：`str::parse::<T>()` 方法。你不需要写 parse_int, parse_float...
//    只需要通过上下文类型声明（如 `let number: i32 =`），编译器就会找到对应类型的
//    `FromStr` trait 实现去进行安全解析！
// 3. 降维打击的 match：可以直接对切片内容 `match &cmd[..]` 进行字符串精确匹配！
// ==============================================================================

use std::env;

fn increase(number: i32) {
    println!("{}", number + 1);
}

fn decrease(number: i32) {
    println!("{}", number - 1);
}

fn help() {
    println!("usage:
match_args <string>
    Check whether given string is the answer.
match_args {{increase|decrease}} <integer>
    Increase or decrease given integer by one.");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // 根据参数个数执行不同分支逻辑
    match args.len() {
        // no arguments passed (仅包含程序自身路径)
        1 => {
            println!("My name is 'match_args'. Try passing some arguments!");
        },
        
        // one argument passed (传入了1个参数)
        2 => {
            // 【类型推导与解析】：
            // 这里并没有写 `.parse::<i32>()`。编译器是怎么知道要解析成什么的？
            // 因为在下面的匹配分支 `Ok(42)` 中，42 是个整数！
            // 编译器像侦探一样往回推，认定这里要调用 `i32` 的 parse 方法。
            match args[1].parse() {
                Ok(42) => println!("This is the answer!"),
                _ => println!("This is not the answer."),
            }
        },
        
        // one command and one argument passed (传入了2个参数，总长度3)
        3 => {
            let cmd = &args[1];
            let num = &args[2];
            
            // 明确声明 `number` 的类型为 `i32`。
            // 这样 `.parse()` 就会返回 `Result<i32, ParseIntError>`
            let number: i32 = match num.parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("error: second argument not an integer");
                    help();
                    return;
                },
            };
            
            // 解析具体的命令
            // `&cmd[..]` 把 String 取出所有元素的切片，降维成 `&str` 类型，以匹配字面量。
            match &cmd[..] {
                "increase" => increase(number),
                "decrease" => decrease(number),
                _ => {
                    eprintln!("error: invalid command");
                    help();
                },
            }
        },
        
        // all the other cases (传入过多参数，_ 表示匹配所有剩余情况)
        _ => {
            help();
        }
    }
}

// # 测试 42 梗
// cargo run -p ch20_std_misc --bin 13_argument_parsing -- 42
// # 测试 increase 命令
// cargo run -p ch20_std_misc --bin 13_argument_parsing -- increase 10
// # 测试错误输入
// cargo run -p ch20_std_misc --bin 13_argument_parsing -- increase not_a_number
