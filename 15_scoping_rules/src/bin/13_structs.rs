// src/bin/13_structs.rs

// 1. 一个持有 i32 引用的元组结构体 `Borrowed`
// 引用的数据必须活得比 `Borrowed` 实例本身更久。
#[derive(Debug)]
struct Borrowed<'a>(&'a i32);

// 2. 一个持有多个引用的具名结构体 `NamedBorrowed`
// 结构体中的所有引用都受到生命周期 `'a` 的统一约束。
#[derive(Debug)]
struct NamedBorrowed<'a> {
    x: &'a i32,
    y: &'a i32,
}

/*
生命周期包含关系：如果在结构体内部存储了一个引用（例如 &'a i32），
编译器必须确保该结构体实例的存活时间绝不能超过其内部引用所指向数据的存活时间。
换句话说，引用的数据必须“活得和结构体一样久，甚至更久”
*/

// 3. 枚举类型中的生命周期标注
// 枚举的变体既可以包含拥有所有权的数据（如 Num），也可以包含借用的引用（如 Ref）。
#[derive(Debug)]
enum Either<'a> {
    Num(i32),
    Ref(&'a i32),
}

fn main() {
    let x = 18;
    let y = 15;

    // 创建结构体和枚举实例，将外部变量的引用安全地装载进去
    let single = Borrowed(&x);
    let double = NamedBorrowed { x: &x, y: &y };
    let reference = Either::Ref(&x);
    let number = Either::Num(y);

    println!("x is borrowed in single: {:?}", single);
    println!("x and y are borrowed in double: {:?}", double);
    println!("x is borrowed in reference enum: {:?}", reference);
    println!("y is stored directly (not borrowed) in number enum: {:?}", number);
}