//! 3.2.1 Type aliases & 3.2.2 use 声明
//! 运行命令：cargo run -p ch03_custom_types --bin 03_enum_type_aliases
//! 静态分析：cargo clippy -p ch03_custom_types --bin 03_enum_type_aliases

#![allow(dead_code)]

// 一个名称极长、冗长的枚举
enum VeryVerboseEnumOfThingsToDoWithNumbers {
    Add,
    Subtract,
}

// 1. 创建显式类型别名
type Operations = VeryVerboseEnumOfThingsToDoWithNumbers;

// 2. 为冗长枚举实现方法：展示 Self 隐式别名
impl VeryVerboseEnumOfThingsToDoWithNumbers {
    fn run(&self, x: i32, y: i32) -> i32 {
        match self {
            // Self 自动成为 VeryVerboseEnumOfThingsToDoWithNumbers 的别名
            Self::Add => x + y,        // 等价于 VeryVerboseEnumOfThingsToDoWithNumbers::Add
            Self::Subtract => x - y,   // 等价于 VeryVerboseEnumOfThingsToDoWithNumbers::Subtract
        }
    }
}

// ------------------------------------------------------------
// 展示 use 声明
enum Stage {
    Beginner,
    Advanced,
}

enum Role {
    Student,
    Teacher,
}

fn main() {
    // === 3.2.1 节测试：使用类型别名访问枚举变体 ===
    // 通过别名 Operations 访问 Add 变体
    let op = Operations::Add;
    let result = op.run(10, 20);
    println!("Operations::Add result: {}", result);

    // === 3.2.2 节测试：通过 use 简化作用域访问 ===
    // 显式导入 Stage 的指定变体
    use Stage::{Advanced, Beginner};
    // 导入 Role 的所有变体 (通配符)
    use Role::*;

    // 此时无需加上 Stage:: 前缀即可直接实例化变量
    let stage = Beginner; // 等价于 Stage::Beginner
    let role = Student;   // 等价于 Role::Student

    match stage {
        // match 匹配中也不需要带前缀
        Beginner => println!("Beginners are starting their learning journey!"),
        Advanced => println!("Advanced learners are mastering their subjects!"),
    }

    match role {
        Student => println!("Students are acquiring knowledge!"),
        Teacher => println!("Teachers are spreading knowledge!"),
    }

    // //! TODO [踩坑练习 1]: 尝试在 main 函数外部全局作用域使用 `use Stage::*;`，
    // //! 观察局部 use 与模块级 use 的作用域范围差别。
    // 局部use仅限于它所在代码块
    // 全局use对当前整个模块文件均有效
    // 为了避免全局污染，如果某个变体别名只在单个函数内使用，推荐写在函数内部局部导入；
    // 如果是全文件高频使用的核心类型，写在文件顶部。

    // //! TODO [踩坑练习 2]: 如果你定义了一个与枚举变体同名的本地变量，例如：
    // //! let Beginner = "test"; 
    // //! 看看 match 时是否会导致模式匹配歧义。
    /*
    避免隐蔽的 Bug：
        在写代码时，如果你想匹配一个枚举，但忘记导入它，
        又没有写 Stage:: 前缀，Rust 编译器不会提示你“未找到该变体”，
        而是会把你的变体名当成一个可以匹配任何东西的临时变量名！这会导致 match 的其他分支全部失效。
    
    规范编码习惯：
        习惯一：模式匹配时尽量加上枚举名前缀，比如 match stage { Stage::Beginner => ... }，这样最稳妥。   
        习惯二：如果省略前缀，务必确保顶部或局部使用了 use Enum::*; 明确导入
    */
}