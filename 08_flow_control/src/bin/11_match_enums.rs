// ch08_flow_control/src/bin/11_match_enums.rs
//! 8.5.3 Destructuring Enums (枚举解构) 精读

#[allow(dead_code)]
enum Color {
    // 单元变体（Unit variant）
    Red,
    Blue,
    Green,
    // 元组变体（Tuple variant）
    RGB(u32, u32, u32),
    HSV(u32, u32, u32),
    HSL(u32, u32, u32),
    CMY(u32, u32, u32),
    CMYK(u32, u32, u32, u32),
}

fn main() {
    let color = Color::RGB(122, 17, 40);

    println!("What color is it?");
    
    // match 可以精准匹配并提取枚举变体内部的数据
    match color {
        Color::Red => println!("The color is Red!"),
        Color::Blue => println!("The color is Blue!"),
        Color::Green => println!("The color is Green!"),

        // 解构元组变体，将其内部的 3 个 u32 绑定到 r, g, b 变量
        Color::RGB(r, g, b) => println!("Red: {}, green: {}, and blue: {}!", r, g, b),

        Color::HSV(h, s, v) => println!("Hue: {}, saturation: {}, value: {}!", h, s, v),

        // 使用 _ 忽略不需要的变体字段（例如忽略 lightness）
        Color::HSL(h, s, _) => println!("Hue: {}, saturation: {}!", h, s),

        Color::CMY(c, m, y) => println!("Cyan: {}, magenta: {}, yellow: {}!", c, m, y),

        Color::CMYK(c, m, y, k) => {
            println!("Cyan: {}, magenta: {}, yellow: {}, key: {}!", c, m, y, k)
        }
    }
}