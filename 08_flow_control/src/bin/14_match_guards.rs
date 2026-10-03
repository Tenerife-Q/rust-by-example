// ch08_flow_control/src/bin/14_match_guards.rs
//! 8.5.6 Guards (模式守卫) 精读

#[allow(dead_code)]
enum Temperature {
    Celsius(i32),
    Fahrenheit(i32),
}

fn main() {
    let temperature = Temperature::Celsius(35);

    // 1. 在模式后加入 `if condition` 作为 Guard   arm if
    match temperature {
        Temperature::Celsius(t) if t > 30 => println!("{}°C is above 30 Celsius", t),
        Temperature::Celsius(t) => println!("{}°C is equal to or below 30 Celsius", t),

        Temperature::Fahrenheit(t) if t > 86 => println!("{}°F is above 86 Fahrenheit", t),
        Temperature::Fahrenheit(t) => println!("{}°F is equal to or below 86 Fahrenheit", t),
    }

    // 2. 深入理解：Guard 与穷尽性检查（Exhaustiveness Check）
    let number: u8 = 4;

    match number {
        // 编译器不认可 Guard 能够穷尽 u8，即使我们在逻辑上写出了 i == 0 和 i > 0
        i if i == 0 => println!("Zero"),
        i if i > 0 => println!("Greater than zero"),
        
        // 必须加上通配符分支 _，否则代码无法编译！
        _ => unreachable!("Should never happen for u8"),
    }
}