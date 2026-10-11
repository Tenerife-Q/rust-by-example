// src/bin/11_phantom_type_parameters.rs
//
// 14.10 Phantom type parameters (幽灵类型参数 / 虚类型)
//
// 本文件展示如何利用 std::marker::PhantomData 在不增加任何内存开销的前提下，
// 为结构体附加“编译期类型标记”，从而实现静态类型隔离。

use std::marker::PhantomData;
use std::mem::size_of;

/// 1. 幽灵元组结构体 (Phantom Tuple Struct)
/// 
/// 语法分析：
/// - `<A, B>`：声明了两个泛型参数。
/// - `A`：真实存储的字段类型（运行时会在内存中占据空间）。
/// - `PhantomData<B>`：虚类型占位符！它在运行时占用 0 字节，
///   其存在仅仅是为了告诉编译器：“请在编译期记住这个结构体与类型 B 相关联”。
#[derive(PartialEq, Debug)]
struct PhantomTuple<A, B>(A, PhantomData<B>);

/// 2. 幽灵结构体 (Phantom Struct)
/// 
/// 与元组结构体逻辑完全一致，只是使用了具名字段的形式。
#[derive(PartialEq, Debug)]
struct PhantomStruct<A, B> {
    first: A,
    phantom: PhantomData<B>,
}

fn main() {
    println!("\n=== 1. 编译期类型隔离验证 ===");

    // 创建两个内部真实数据完全相同（都是字符 'Q'）的变量：
    // tuple1 被标记了 f32（类型为 PhantomTuple<char, f32>）
    // tuple2 被标记了 f64（类型为 PhantomTuple<char, f64>）
    let tuple1: PhantomTuple<char, f32> = PhantomTuple('Q', PhantomData);
    let tuple2: PhantomTuple<char, f64> = PhantomTuple('Q', PhantomData);

    println!("tuple1 运行时的真实内容: {:?}", tuple1);
    println!("tuple2 运行时的真实内容: {:?}", tuple2);

    // 【疑惑点验证】：为什么不能 `tuple1 == tuple2`？
    // 取消下行注释，cargo check 会直接给出类型不匹配错误（E0308）：
    // expected `PhantomTuple<char, f32>`, found `PhantomTuple<char, f64>`
    // 
    // println!("tuple1 == tuple2 ? {}", tuple1 == tuple2);

    // 结构体形式的幽灵类型测试
    let struct1: PhantomStruct<char, f32> = PhantomStruct {
        first: 'Q',
        phantom: PhantomData,
    };
    let struct2: PhantomStruct<char, f64> = PhantomStruct {
        first: 'Q',
        phantom: PhantomData,
    };

    println!("struct1 运行时的真实内容: {:?}", struct1);
    println!("struct2 运行时的真实内容: {:?}", struct2);

    // 取消下行注释同样会报 E0308 类型不匹配错误：
    // println!("struct1 == struct2 ? {}", struct1 == struct2);

    println!("\n=== 2. 内存布局与零成本抽象（Zero-Cost Abstraction）证明 ===");

    // char 在 Rust 中固定占用 4 个字节 (UTF-32)
    println!("size_of::<char>()                       = {} 字节", size_of::<char>());
    
    // PhantomData 不管带什么泛型，大小始终为 0 字节！
    println!("size_of::<PhantomData<f32>>()           = {} 字节", size_of::<PhantomData<f32>>());
    println!("size_of::<PhantomData<f64>>()           = {} 字节", size_of::<PhantomData<f64>>());

    // PhantomTuple 的整体内存大小严格等于 char 的 4 字节，PhantomData 没有带来任何内存负担！
    println!("size_of::<PhantomTuple<char, f32>>()   = {} 字节", size_of::<PhantomTuple<char, f32>>());
    println!("size_of::<PhantomTuple<char, f64>>()   = {} 字节", size_of::<PhantomTuple<char, f64>>());

    // 核心断言校验
    assert_eq!(size_of::<PhantomData<f32>>(), 0);
    assert_eq!(size_of::<PhantomTuple<char, f32>>(), size_of::<char>());

    println!("\n验证结论：PhantomData 成功在 0 内存开销下实现了编译期类型防护！");
}