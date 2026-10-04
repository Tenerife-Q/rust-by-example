// 9.2 Associated functions & Methods 关联函数与方法
// 深度剖析：方法本质、解语法糖（Desugaring）、自动引用/解引用与三大 self 应用场景

// ============================================================================
// 【知识点与底层逻辑总结】
//
// 1. 方法与关联函数的本质：
//    在 Rust 编译器内部，并没有独立的“方法”类型，只有关联函数。
//    所谓的点号语法 `instance.method()` 与 `self` 参数，完全是编译器为了符合面向对象习惯而提供的语法糖。
//
// 2. 语法糖与解语法糖对照表：
//    -----------------------------------------------------------------------------------
//    分类          | 语法糖写法（Sugar）      | 解语法糖后（Desugared） | 底层关联函数签名
//    -----------------------------------------------------------------------------------
//    关联函数       | fn new(x: f64) -> Self  | fn new(x: f64) -> Self | Point::new(x: f64) -> Point
//    不可变借用方法 | fn area(&self) -> f64   | fn area(self: &Self)   | Rectangle::area(self: &Rectangle) -> f64
//    可变借用方法   | fn translate(&mut self) | fn translate(self: &mut Self) | Rectangle::translate(self: &mut Rectangle)
//    所有权转移方法 | fn destroy(self)        | fn destroy(self: Self) | Pair::destroy(self: Pair)
//    -----------------------------------------------------------------------------------
//    * Self（大写）：类型关键字，代表当前 impl 块对应的类型名称（如 Rectangle）。
//    * self（小写）：变量名，代表调用该方法的实例对象本身。
//
// 3. 自动引用与自动解引用（Auto-referencing & Auto-dereferencing）：
//    在 Rust 中，只有 `.` 运算符。当编写 `instance.method()` 时，编译器会根据
//    方法要求的 self 类型，自动推导并插入 `&`、`&mut` 或 `*`，还原为 `Type::method(&instance)`。
//
// 4. 三大 self 参数底层语义与场景分类：
//    ┌────────────────────────────────────────────────────────────────────────┐
//    │                           self 参数的类型                              │
//    └───────────────────────────────────┬────────────────────────────────────┘
//                                        │
//         ┌──────────────────────────────┼──────────────────────────────┐
//         ▼                              ▼                              ▼
//    self: &Self                    self: &mut Self                self: Self
//    (&self)                        (&mut self)                    (self)
//    不可变借用/只读指针            可变借用/独占指针              所有权转移/按值消费
//  ┌────────────────────┐         ┌────────────────────┐         ┌────────────────────┐
//  │ 1. 只读数据查询    │         │ 1. 修改内部字段    │         │ 1. 显式资源销毁    │
//  │ 2. 状态检查/导出   │         │ 2. 重置/更新缓存   │         │ 2. 类型转换(Into)  │
//  │ 3. 多线程并发安全  │         │ 3. 要求变量为 mut  │         │ 3. 链式 Builder    │
//  └────────────────────┘         └────────────────────┘         └────────────────────┘
// ============================================================================

struct Point {
    x: f64,
    y: f64,
}

impl Point {
    // 关联函数（Associated Function）：无 self 参数，通常作为构造函数
    // 显式解语法糖写法与标准写法一致
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }
}

struct Rectangle {
    p1: Point,
    p2: Point,
}

impl Rectangle {
    // 语法糖写法：fn area(&self) -> f64
    // 解语法糖后：显式指定参数名 self，类型为 &Self（即 &Rectangle）
    // 场景：只读计算，不修改实例状态，支持并发只读访问
    fn area(self: &Self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;

        ((x1 - x2) * (y1 - y2)).abs()
    }

    // 只读借用方法
    fn perimeter(self: &Self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;

        2.0 * ((x1 - x2).abs() + (y1 - y2).abs())
    }

    // 语法糖写法：fn translate(&mut self, x: f64, y: f64)
    // 解语法糖后：显式指定参数名 self，类型为 &mut Self（即 &mut Rectangle）
    // 场景：独占修改内部数据，调用者变量本身必须声明为 mut
    fn translate(self: &mut Self, x: f64, y: f64) {
        self.p1.x += x;
        self.p2.x += x;

        self.p1.y += y;
        self.p2.y += y;
    }
}

struct Pair(Box<i32>, Box<i32>);

impl Pair {
    // 语法糖写法：fn destroy(self)
    // 解语法糖后：显式指定参数名 self，类型为 Self（即 Pair）
    // 场景：转移所有权并消费/清理资源，调用后原变量失效
    fn destroy(self: Self) {
        let Pair(first, second) = self;
        println!("Destroying Pair({}, {})", first, second);
    }
}

fn main() {
    // 1. 关联函数调用（使用 Type::func() 语法）
    let rectangle = Rectangle {
        p1: Point::origin(),
        p2: Point::new(3.0, 4.0),
    };

    // 2. 只读方法调用对比：
    // 点号语法糖：rectangle.perimeter()
    // 编译器底层还原的关联函数调用：Rectangle::perimeter(&rectangle)
    println!("Rectangle perimeter (Desugared): {}", Rectangle::perimeter(&rectangle));
    println!("Rectangle area (Sugar): {}", rectangle.area());

    let mut square = Rectangle {
        p1: Point::origin(),
        p2: Point::new(1.0, 1.0),
    };

    // 3. 可变方法调用对比：
    // 点号语法糖：square.translate(1.0, 1.0)
    // 编译器底层还原的关联函数调用：Rectangle::translate(&mut square, 1.0, 1.0)
    Rectangle::translate(&mut square, 1.0, 1.0);

    // 4. 所有权转移/消费方法调用对比：
    let pair = Pair(Box::new(1), Box::new(2));

    // 点号语法糖：pair.destroy()
    // 编译器底层还原的关联函数调用：Pair::destroy(pair)
    Pair::destroy(pair);

    // 此处 pair 已经被 Pair::destroy 函数消费，不能再次使用
}