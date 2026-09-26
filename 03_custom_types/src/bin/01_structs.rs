//! 3.1 Structures (结构体) 精读与调试代码
//! 知识点包含：三种结构体形态、更新语法、模式匹配解构、所有权与 Copy 特性分析

#![allow(dead_code)]

// 派生 Debug Trait 以支持 {:?} 格式化输出
#[derive(Debug)]
struct Person {
    name: String, // String 属于堆内存所有权类型，未实现 Copy
    age: u8,
}

// 1. 单元结构体：ZST (Zero Sized Type)，在栈上不占用空间 (0 bytes)，常用于标记状态或实现 Trait
#[derive(Debug)]
struct Unit;

// 2. 元组结构体：具有强类型名称的具名元组，常用于 Newtype 模式包装类型
#[derive(Debug)]
struct Pair(i32, f32);

// 3. 经典的 C 语言风格具名字段结构体
// 注意：派生了 Copy, Clone 宏。因为内部所有字段 (f32) 都实现了 Copy，所以 Point 拥有栈上按位复制的能力！
#[derive(Debug, Copy, Clone)]
struct Point {
    x: f32,
    y: f32,
}

// 结构体嵌套：未派生 Copy 宏，因此传递 Rectangle 会触发所有权 Move
#[derive(Debug)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

/// 计算矩形面积
/// - 参数使用 `&Rectangle` (不可变借用)：因为 Rectangle 没有实现 Copy，借用可以避免所有权被移走导致原变量失效
fn rect_area(rect: &Rectangle) -> f32 {
    // 语法 1：使用点运算符逐级访问字段
    let width = (rect.bottom_right.x - rect.top_left.x).abs();
    let height = (rect.bottom_right.y - rect.top_left.y).abs();
    width * height

    // //! TODO [嵌套解构练习]: 尝试用一行 nested destructuring 来替代上面两行取值：
    // let Rectangle { 
    //                 top_left: Point { x: x1, y: y1 },
    //                 bottom_right: Point { x: x2, y: y2 } 
    //               } = rect;
    // (x2 - x1).abs() * (y1 - y2).abs()
}

/// 给定左上角坐标 Point 和边长 side，构造正方形
/// - 参数 `top_left: Point` 采用值传递：由于 Point 实现了 Copy，传参时自动在栈上按位复制，不影响原 point 变量
fn square(top_left: Point, side: f32) -> Rectangle {
    Rectangle {
        top_left, // 语法糖：当变量名与字段名完全相同时可省略 `top_left: top_left`
        bottom_right: Point {
            x: top_left.x + side,
            y: top_left.y + side,
        },
    }
}

fn main() {
    // ==========================================
    // 1. 字段初始化简写 (Field init shorthand)
    // ==========================================
    let name = String::from("Peter");
    let age = 27;
    let peter = Person { name, age }; // 简写：省略 name: name, age: age
    println!("{:?}", peter);

    // 💡【所有权移出踩坑点】：
    // name 变量的所有权在上面已经被转移 (Move) 给了 peter.name！
    // 取消下一行注释并运行 cargo check 观察报错：use of moved value: `name`
    // println!("{}", name);

    // ==========================================
    // 2. 实例化与访问 Point / 元组结构体
    // ==========================================
    let point = Point { x: 5.2, y: 0.4 };
    let another_point = Point { x: 10.3, y: 0.2 };

    println!("point coordinates: ({}, {})", point.x, point.y);

    // ==========================================
    // 3. 结构体更新语法 (Struct update syntax)
    // ==========================================
    // 用法剖析：指定部分字段 (x: 10.3)，剩余未指定的字段 (y) 从 another_point 中补全。
    // 注意：`..another_point` 必须写在最后。
    // 所有权注意：若字段未实现 Copy (如 String)，another_point 的对应字段会被转移；
    // 这里 f32 实现了 Copy，因此按位复制，another_point 在此操作后依然完好可用！
    let bottom_right = Point {
        x: 10.3,
        ..another_point
    };
    println!("second point: ({}, {})", bottom_right.x, bottom_right.y);

    // ==========================================
    // 4. 结构体解构 (Destructuring) 详细规则
    // ==========================================
    // 模式匹配原理：`Point { 字段名: 绑定到的变量名 }`
    // - 提取 point.x 的值，赋值给新变量 left_edge
    // - 提取 point.y 的值，赋值给新变量 top_edge
    let Point {
        x: left_edge,
        y: top_edge,
    } = point;

    // 使用解构出来的变量重新组装 Rectangle
    let _rectangle = Rectangle {
        top_left: Point {
            x: left_edge,
            y: top_edge,
        },
        // 简写：此处 bottom_right 是上面通过 Struct Update 创建的同名局部变量
        bottom_right,
    };

    // 元组结构体的实例化与按位置解构
    let _unit = Unit;
    let pair = Pair(1, 0.1);

    println!("pair contains {:?} and {:?}", pair.0, pair.1);

    // 元组解构：按位置顺序提取 `.0` 到 integer，提取 `.1` 到 decimal
    let Pair(integer, decimal) = pair;
    println!("pair contains {:?} and {:?}", integer, decimal);

    // ==========================================
    // 5. 函数调用与借用/Copy 验证
    // ==========================================
    let area = rect_area(&_rectangle);
    println!("rectangle area: {}", area);

    // 验证 Point 的 Copy 特性：即使 point 被直接传入 square，由于 Point 实现了 Copy，
    // point 在传入后并没有被销毁，下面依然可以继续作为合法变量使用！
    let square_rect = square(point, 5.0);
    let square_area = rect_area(&square_rect);
    println!("square area: {}", square_area);

    // //! TODO [踩坑练习]: 尝试在 main 结尾再次使用 `point`，验证其是否仍然有效：
    println!("point is still alive: {:?}", point);
}