use std::fmt; // 导入 fmt 模块

/* 
    fmt::Display 特性
    对应占位符{}
    无法通过#[derive(Debug)]自动实现
    需要手写impl fmt::Display for ... 实现
    很多traits都需要手动实现，尤其是那些需要自定义行为的traits。
*/

// 定义一个元组结构体
#[derive(Debug)] // 同时保留 Debug，方便对比输出
struct MinMax(i64, i64);

// 手工为 MinMax 实现 Display 特性
impl fmt::Display for MinMax {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // self.0 和 self.1 分别代表元组结构体里的第 0 和第 1 个元素
        write!(f, "({}, {})", self.0, self.1)
    }
}

// 定义一个带属性名的结构体
#[derive(Debug)]
struct Point2D {
    x: f64,
    y: f64,
}

impl fmt::Display for Point2D {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // 自定义打印格式：只输出坐标值，不带类型名 Point2D
        write!(f, "x: {}, y: {}", self.x, self.y)
        // 这里的write!宏会将格式化后的字符串写入到f中，
        // f是一个可变引用，表示我们可以修改f的值,并返回一个fmt::Result
        // fmt::Result是一个Result类型，表示格式化操作的结果，Ok表示成功，Err表示失败
    }
}

#[derive(Debug)]
struct Complex {
    real: f64,
    imag: f64,
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // 这里参数&self是一个不可变引用，表示我们不能修改self的值
        // 这里的f是一个可变引用，表示我们可以修改f的值
        // f: &mut fmt::Formatter 是一个格式化器，它提供了写入输出的功能
        // write!宏会将格式化后的字符串写入到f中，f是一个可变引用，表示我们可以修改f的值
        // 当下面main函数中调用println!("Display: {}", complex)时，
        // println!宏会调用complex的Display特性实现中的fmt方法，
        // 将格式化后的字符串写入到f中，然后println!宏会将f中的内容输出到标准输出
        write!(f, "{} + {}i", self.real, self.imag)
    }
}

fn main() {
    let minmax = MinMax(0, 14);

    println!("Compare structures:");
    println!("Display: {}", minmax);   // 输出: (0, 14)
    println!("Debug:   {:?}", minmax); // 输出: MinMax(0, 14)

    let point = Point2D { x: 3.3, y: 7.2 };
    println!("Compare points:");
    println!("Display: {}", point);   // 输出: x: 3.3, y: 7.2
    println!("Debug:   {:?}", point); // 输出: Point2D { x: 3.3, y: 7.2 }

    // 体验 Display 带来的 .to_string() 能力
    let point_str: String = point.to_string();
    println!("Converted to string: {}", point_str);

    let complex = Complex { real: 3.3, imag: 7.2 };
    println!("Compare complex numbers:");
    println!("Display: {}", complex);   // 输出: 3.3 + 7.2i
    println!("Debug:   {:?}", complex); // 输出: Complex { real: 3.3, imag: 7.2 }
}