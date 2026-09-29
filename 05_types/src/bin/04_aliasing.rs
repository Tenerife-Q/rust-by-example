// 1. 定义三个不同的类型别名，但它们底层全都是 u64
type NanoSecond = u64;
type Inch = u64;
type U64 = u64;

// 【故意踩坑体验 1】：把下一行的别名改成小写试试
// type my_int = u64; 
// 运行 cargo check 会看到提示：warning: type `my_int` should have an upper camel case name

fn main() {
    // 使用别名来声明变量
    // 可以通过 as u64 或者字面量直接赋值，因为它们物理上就是 u64
    let nanoseconds: NanoSecond = 5 as u64;
    let inches: Inch = 2 as U64;

    // =========================================================================
    // 重点分析：类型别名不具备“强类型隔离”能力！
    // =========================================================================
    // 虽然语义上“纳秒”和“英寸”是完全不同的物理单位，
    // 但因为 type 只是别名（Alias），Rust 编译器会将它们看作完全等价的 u64。
    // 因此，直接相加在语法和类型检查上完全合法！
    println!(
        "{} nanoseconds + {} inches = {} unit?",
        nanoseconds,
        inches,
        nanoseconds + inches // 5 + 2 = 7
    );

    /*
    真正类型安全的做法是使用元组结构体 (Tuple Struct) 
    或者新类型模式 (Newtype Pattern) 来封装不同的物理单位，
    这样编译器就会在类型层面区分它们，避免混用。
    例如：
    struct NanoSecond(u64);
    struct Inch(u64);
    这样，NanoSecond 和 Inch 就是两个完全不同的类型，编译器会阻止它们之间的直接相加操作。
    你可以尝试将上述的别名改为元组结构体，并观察编译器如何报错，提示类型不匹配。
    这就是类型别名与新类型模式在 Rust 中的本质区别：
    类型别名只是一个语义上的标签，而新类型模式则创建了一个全新的类型，具有独立的类型检查和安全性。
    这也是 Rust 语言在类型系统设计上的一个重要理念：通过类型来表达语义，增强代码的可读性和安全性。
    */

    // =========================================================================
    // 工业级实用场景：简化复杂泛型 (Type Alias in Real World)
    // =========================================================================
    // 假设我们有一个非常长、非常复杂的泛型类型：
    // std::result::Result<(u32, String), std::io::Error>
    // 我们可以用 type 别名把它打包成轻量的自定义名称：
    type CustomResult<T> = Result<T, String>;

    let res: CustomResult<i32> = Ok(42);
    match res {
        Ok(val) => println!("CustomResult val: {}", val),
        Err(e) => println!("Error: {}", e),
    }
}