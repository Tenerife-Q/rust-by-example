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

/*
structs enums区别
这部分是 Rust 面向对象与数据建模的最核心抽象概念。下面将用对比表、底层原理与场景选择，为你彻底理清 `struct`、`enum` 以及各自配合 `impl` 的区别与选用指南。

---

### 一、 `struct` vs `enum`：数据布局的本质区别

在底层内存与语义上，两者的根本差异在于“组合方式”：

* **`struct`（结构体）是“与”关系（Product Type / 积类型）**
* 一个结构体包含的**每一个字段都同时存在**于内存中。
* **内存大小**：所有字段大小之和（加上内存对齐）。
* **适用场景**：当你需要表示一个**完整实体的多个属性**时（比如用户有 `id` **且** 有 `name` **且** 有 `email`）。


* **`enum`（枚举）是“或”关系（Sum Type / 和类型 / 标记联合体）**
* 一个枚举在同一时刻**只能是多个变体中的某一个**。
* **内存大小**：最大变体的大小 + 判别值（Tag）的大小（加上对齐）。
* **适用场景**：当你需要表示**互斥的状态或多态的数据**时（比如网络请求的结果只能是 `Success` **或** `Error` **或** `Loading`）。



#### 对比总结表：

| 维度 | `struct` (结构体) | `enum` (枚举) |
| --- | --- | --- |
| **逻辑关系** | AND (同时拥有 A **和** B) | OR (要么是 A，要么是 B) |
| **内存占用** | 包含所有字段的字节数 | 仅包含当前激活变体字节数 + Tag 判别值 |
| **多态方式** | 搭配 Trait 实现**动态/静态多态**（如 `dyn Trait` 或泛型） | 原生支持**数据多态**（不同变体可携带完全不同类型的数据） |
| **匹配要求** | 解构时直接访问字段 | 必须使用 `match` 或 `if let` 穷尽所有变体 |

---

### 二、 为 `struct` 与 `enum` 实现方法（`impl`）的区别

无论是在 `struct` 还是 `enum` 上使用 `impl`，语法的基本形式（如定义方法、关联函数、`self` / `&self` / `&mut self` 所有权传递）都是一致的，但**内部的具体处理逻辑**有着显著差异：

#### 1. 为 `struct` 实现 `impl`

* **处理逻辑**：直接访问固定的字段（例如 `self.x` 或 `self.name`）。
* **特点**：逻辑明确，方法内部通常不需要做分支判断，直接操作字段。

```rust
struct Circle {
    radius: f64,
}

impl Circle {
    // 直接操作固定字段 radius
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

```

#### 2. 为 `enum` 实现 `impl`

* **处理逻辑**：内部**必须使用 `match self**` 对当前变体进行分支匹配与解构。
* **特点**：可以统一不同变体的行为，将状态分发（Dispatch）隐藏在内部，对外暴露统一的方法接口。

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

impl Message {
    // 统一处理不同变体的行为
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit signal received"),
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::Write(text) => println!("Text: {}", text),
        }
    }
}

```

---

### 三、 为 `struct` / `enum` 实现 Trait（`impl Trait for Type`）的区别

Trait（特征）在 Rust 中充当“接口”的角色，定义了某种通用的能力（如 `Draw` 绘图、`Serialize` 序列化）。

#### 1. `impl Trait for Struct`（最常见的模式）

* **设计哲学**：**“按能力组合（Composition over Inheritance）”**。
* **使用场景**：不同的实体结构体，需要具备某种相同的行为或能力。

```rust
trait Draw {
    fn draw(&self);
}

struct Button { width: u32, height: u32 }
struct TextField { placeholder: String }

// Button 和 TextField 都是结构体，但都实现了相同的 Draw 接口
impl Draw for Button {
    fn draw(&self) { /* 渲染按钮 */ }
}

impl Draw for TextField {
    fn draw(&self) { /* 渲染输入框 */ }
}

```

#### 2. `impl Trait for Enum`（闭合集合的多态优化）

* **设计哲学**：**“有限状态集的能力统一”**。
* **使用场景**：当系统中需要符合某种 Trait 行为的具体类型集合是**固定且有限**的时，用 `enum` 实现该 Trait 可以替代复杂的指针多态（如 `Box<dyn Trait>`），从而**消除动态分派（Dynamic Dispatch）开销，大幅提升性能与内存连续性**。

```rust
enum UIComponent {
    Btn(Button),
    Txt(TextField),
}

// 整个 UIComponent 枚举实现了 Draw 特征
impl Draw for UIComponent {
    fn draw(&self) {
        match self {
            UIComponent::Btn(b) => b.draw(),
            UIComponent::Txt(t) => t.draw(),
        }
    }
}

```

---

### 四、 实战选型指南：什么时候用什么？

#### 1. 何时使用 `struct`？

* 你需要建模一个具体的**名词/实体**（如 `User`、`DatabaseConfig`、`Transaction`）。
* 它的属性是确定的，所有属性需要同时存在。

#### 2. 何时使用 `enum`？

* 你需要建模一个**状态机**（如 `State::Pending` -> `State::Running` -> `State::Finished`）。
* 你需要建模一个可能失败或包含可选值的结果（如 Rust 标准库的 `Result<T, E>` 和 `Option<T>`）。
* 你需要表示**不同形式的某种同类数据**（如 AST 语法树节点：`Expr::Number(i32)`、`Expr::Add(Box<Expr>, Box<Expr>)`）。

#### 3. 架构设计：什么时候用 `enum` + `impl Trait`？什么时候用 `struct` + `impl Trait`？

| 决策维度 | 选择 `enum` + `impl Trait` (枚举闭合集合) | 选择 `struct` + `impl Trait` (Trait 扩展接口) |
| --- | --- | --- |
| **变体数量** | **已知且固定**（系统内部定义的几种变体） | **开放且无限扩展**（允许第三方库增加新类型） |
| **底层性能** | 零开销静态分派，数据在栈上连续存储，速度极快 | 需借助 `dyn Trait`（指针+虚表，存在寻址开销） |
| **代表场景** | 状态机、错误枚举 `MyError`、解析器 AST 节点 | 插件系统、GUI 组件库、数据库驱动抽象 |

---

### 总结口诀

* **造数据**：全部都要用 `struct`，多选一用 `enum`。
* **写方法**：`struct` 访问字段，`enum` 模式匹配。
* **抽象能力**：开放扩展用 `struct` 挂 Trait，闭合性能选 `enum` 实现 Trait！
*/