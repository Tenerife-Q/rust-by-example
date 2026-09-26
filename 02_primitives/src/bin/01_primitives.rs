// ch02_primitives/src/bin/01_primitives.rs

fn main() {
    // 1. 显式类型标注 (Type Annotations)
    let a_float: f64 = 1.0; // 标准标注
    let an_integer = 5i32; // 后缀标注 (Suffix Annotation)

    // 2. 默认类型推导
    let default_float = 3.0; // 默认为 `f64`
    let default_integer = 7; // 默认为 `i32`

    // 3. 上下文类型推导 (Contextual Inference)
    // 编译器先看到 inferred_type 是某种整数，直到下一行赋了一个 i64 的值，推导出 inferred_type 为 i64
    let mut inferred_type = 12; 
    inferred_type = 4294967296i64; // 此处限定了 inferred_type 为 i64

    // 4. 可变性与类型绑定约束
    let mut mutable = 12; // 自动推导为 i32
    mutable = 21;
    
    // 【踩坑实验 1】：取消下一行的注释，观察编译器如何禁止改变可变变量的类型
    // mutable = true; // 编译器报错 expected i32, found bool 不能改变可变变量的类型

    // 5. 变量遮蔽 (Shadowing) - 可以改变类型与可变性
    let mutable = true; // 重新声明，遮蔽了之前的整型 mutable

    // 6. 复合类型初探
    let my_array: [i32; 5] = [1, 2, 3, 4, 5];// [i32; 5] 表示一个长度为 5 的 i32 数组
    let my_tuple = (5u32, 1u8, true, -5.04f32);
    /*
        元组 (Tuple) 是一种复合类型，可以将多个不同类型的值组合在一起。
        元组的长度是固定的，且每个元素的类型可以不同。
        元组的元素可以通过索引访问，例如 my_tuple.0 访问第一个元素。

        数组（Array）是另一种复合类型，它包含固定数量的相同类型的元素。
        数组的长度在编译时就确定了，且所有元素的类型必须相同。
        数组的元素可以通过索引访问，例如 my_array[0] 访问第一个元素。
    */

    println!("a_float: {a_float}");
    println!("an_integer: {an_integer}");
    println!("default_float: {default_float}");
    println!("default_integer: {default_integer}");
    println!("inferred_type: {inferred_type}");
    println!("shadowed mutable: {mutable}");
    println!("my_array: {:?}", my_array);
    println!("my_tuple: {:?}", my_tuple);
}