mod my {
    // 包含公共字段的公共结构体（泛型 T）
    pub struct OpenBox<T> {
        pub contents: T,
    }

    // 包含私有字段的公共结构体（泛型 T）
    pub struct ClosedBox<T> {
        contents: T,
    }

    impl<T> ClosedBox<T> {
        // 公共构造方法：外部唯一创建 ClosedBox 实例的途径
        pub fn new(contents: T) -> ClosedBox<T> {
            ClosedBox { contents }
        }
    }
}

fn main() {
    // 1. 公共结构体 + 公共字段：可以直接使用字面量语法初始化，也可以直接访问字段
    let open_box = my::OpenBox {
        contents: "public information",
    };
    println!("The open box contains: {}", open_box.contents);

    // 2. 公共结构体 + 私有字段：只能通过公共构造函数创建
    let _closed_box = my::ClosedBox::new("classified information");

    // =========================================================================
    // 编译报错验证练习（取消注释可触发编译器报错）
    // =========================================================================

    // 报错：ClosedBox 内部包含私有字段 contents，外部不可使用字面量语法直接构造实例
    // let closed_box = my::ClosedBox { contents: "classified information" };

    // 报错：contents 字段在 my 模块外部不可见
    // println!("The closed box contains: {}", _closed_box.contents);
}