// src/bin/01_generics.rs

// 1. 定义一个具象类型（Concrete Type）`A`
// 占位 0 字节的类单元结构体（Unit-like Struct）
struct A;

// 2. 定义一个具象结构体 `Single`
// 注意：虽然这里引用了类型 A，但因为没有 `<T>` 声明，
// 所以 `Single` 是一个具体的（Concrete）元组结构体，只接受 `A` 类型的字段。
struct Single(A);

// 3. 定义一个泛型结构体 `SingleGen<T>`
// 尖括号 `<T>` 必须出现在结构体名称之后，表示 `T` 是一个泛型类型参数。
// 这里的 `T` 可以代表任何 Rust 类型（包括上面的具象类型 `A`）。
struct SingleGen<T>(T);

fn main() {
    // ----------------------------------------------------
    // 具象类型的实例化
    // ----------------------------------------------------
    // `Single` 只能用具象类型 `A` 实例化
    let _s = Single(A);

    // ----------------------------------------------------
    // 泛型类型的显式类型指定 (Explicit Type Specification)
    // ----------------------------------------------------
    // 明确告诉编译器：`SingleGen` 中的 `T` 是 `char` 类型
    // 此时类型为 SingleGen<char>
    let _char: SingleGen<char> = SingleGen('a');

    // ----------------------------------------------------
    // 泛型类型的隐式类型推导 (Implicit Type Inference)
    // ----------------------------------------------------
    // 编译器会自动根据传入的实参推导 `T` 的类型：

    // 传入具象类型 `A`，推导出 `T` = `A`，即 `SingleGen<A>`
    let _t = SingleGen(A);

    // 传入整型字面量 `6`，默认推导出 `T` = `i32`，即 `SingleGen<i32>`
    let _i32 = SingleGen(6);

    // 传入字符字面量 `'a'`，推导 `T` = `char`，即 `SingleGen<char>`
    let _implicit_char = SingleGen('a');

    println!("14.1 Generics 基础概念与类型推导验证通过！");
}