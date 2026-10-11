// src/bin/12_unit_clarification.rs
//
// 14.10.1 Testcase: unit clarification (测试实例：单位检查)
//
// 本文件通过为带幽灵类型标记的结构体实现加法重载 (std::ops::Add)，
// 展现如何利用 Rust 类型系统在编译期拦截物理单位混淆的严重错误。

use std::marker::PhantomData;
use std::ops::Add;

/// 1. 定义用作物理单位标记的“空枚举”(Void Enums)
/// 
/// 【疑惑点释疑】：
/// 为什么大括号里是空的？因为我们不需要在运行时创建 Inch 或 Mm 的具体变量！
/// 它们存在的唯一价值就是在编译期提供类型名称，充当类型系统的“标签”。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Inch {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mm {}

/// 2. 带有单位幽灵标记的长度结构体 Length<Unit>
/// 
/// 结构体内部封装了一个 f64 的浮点数存储实际数值，
/// 同时也挂上了 PhantomData<Unit> 用来标注该数值的物理单位（Inch 还是 Mm）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length<Unit>(pub f64, pub PhantomData<Unit>);

/// 3. 实现加法重载 (Add Trait)
/// 
/// 【核心逻辑】：
/// 注意 `impl<Unit> Add for Length<Unit>` 这一行代码：
/// 它规定了 `Length<Unit> + Length<Unit>` 的加法规则。
/// 只有加号左边和右边的单位泛型 `Unit` 完全一致时，这个加法才能在编译期通过匹配！
impl<Unit> Add for Length<Unit> {
    // 关联类型定义：两个相同单位的长度相加，返回的依然是相同单位的长度
    type Output = Length<Unit>;

    fn add(self, rhs: Length<Unit>) -> Length<Unit> {
        // self.0 和 rhs.0 执行的是 f64 原生浮点数的底层加法；
        // 第二个参数构造一个 PhantomData 占位符返回。
        Length(self.0 + rhs.0, PhantomData)
    }
}

fn main() {
    println!("\n=== 1. 同单位合法运算演示 ===");

    // 创建一个 12.0 英寸的变量，显式指定单位标记为 Inch
    let one_foot: Length<Inch> = Length(12.0, PhantomData);
    // 创建一个 1000.0 毫米的变量，显式指定单位标记为 Mm
    let one_meter: Length<Mm> = Length(1000.0, PhantomData);

    // 【正确计算】：Length<Inch> + Length<Inch> -> 允许执行！
    let two_feet = one_foot + one_foot;
    
    // 【正确计算】：Length<Mm> + Length<Mm> -> 允许执行！
    let two_meters = one_meter + one_meter;

    println!("one_foot + one_foot   = {:?} 英寸", two_feet.0);
    println!("one_meter + one_meter = {:?} 毫米", two_meters.0);

    println!("\n=== 2. 编译期非法单位计算拦截 ===");

    // 【疑惑点释疑】：如果我们试图将“英寸”与“毫米”直接相加会怎样？
    //
    // 取消下行代码的注释，cargo check 会直接给出明确的编译错误：
    // error[E0308]: mismatched types
    // expected `Length<Inch>`, found `Length<Mm>`
    // 
    // let illegal_sum = one_foot + one_meter;

    println!("\n=== 3. 验证内存布局（零成本抽象） ===");
    use std::mem::size_of;

    println!("f64 原生类型大小         = {} 字节", size_of::<f64>());
    println!("Length<Inch> 结构体大小  = {} 字节", size_of::<Length<Inch>>());
    println!("Length<Mm> 结构体大小    = {} 字节", size_of::<Length<Mm>>());

    // 核心验证：加了单位保护的 Length<Inch> 与原生的 f64 在内存中一模一样，都是 8 字节！
    assert_eq!(size_of::<Length<Inch>>(), size_of::<f64>());
    assert_eq!(size_of::<Length<Mm>>(), size_of::<f64>());

    println!("\n总结：利用 PhantomData，我们在零内存开销、零运行时性能损失的前提下，完全消除了单位混淆的安全隐患！");
}