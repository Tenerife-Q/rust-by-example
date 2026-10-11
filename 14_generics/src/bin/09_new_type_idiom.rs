// src/bin/09_new_type_idiom.rs
//
// 14.8 New Type Idiom (Newtype 模式)
//
// 本小节展示如何利用单元素元组结构体创建独立的类型，
// 以实现在编译期强制校验参数类型安全，并结合内存布局与解构方法进行深度剖析。

/// 封装英里单位的 Newtype
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Miles(pub f64);

/// 封装公里单位的 Newtype
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kilometers(pub f64);

impl Miles {
    /// 将英里转换为公里
    pub fn to_kilometers(&self) -> Kilometers {
        Kilometers(self.0 * 1.609_344)
    }
}

impl Kilometers {
    /// 将公里转换为英里
    pub fn to_miles(&self) -> Miles {
        Miles(self.0 / 1.609_344)
    }
}

/// 判断指定英里距离是否达到马拉松标准（>= 26.2 英里）
///
/// 注意：该函数严格限定接收 &Miles 类型参数，传入 &Kilometers 会在编译期直接报错！
pub fn is_a_marathon(distance: &Miles) -> bool {
    distance.0 >= 26.2
}

fn main() {
    let distance = Miles(30.0);
    let distance_km = distance.to_kilometers();

    // 1. 类型安全验证
    println!("Is {} miles a marathon? {}", distance.0, is_a_marathon(&distance));
    println!(
        "Is {} km (converted) a marathon? {}",
        distance_km.0,
        is_a_marathon(&distance_km.to_miles())
    );

    // 【编译错误示例】：
    // 如果取消下行注释，编译器会拦截并报错：
    // expected `&Miles`, found `&Kilometers`
    //
    // println!("Is a marathon? {}", is_a_marathon(&distance_km));

    println!("\n--- 提取底层基础类型 (Base Type) 的方法 ---");

    let marathon_distance = Miles(42.195);

    // 方法一：通过元组字段索引 `.0` 访问
    let primitive_1: f64 = marathon_distance.0;
    println!("方法一 (.0 索引提取): {}", primitive_1);

    // 方法二：通过元组模式匹配 (Destructuring) 解构提取
    let Miles(primitive_2) = marathon_distance;
    println!("方法二 (模式匹配解构): {}", primitive_2);

    println!("\n--- 深入剖析：内存布局与零成本抽象 ---");
    use std::mem::{align_of, size_of};

    println!("size_of::<f64>()        = {} bytes", size_of::<f64>());
    println!("size_of::<Miles>()      = {} bytes", size_of::<Miles>());
    println!("align_of::<f64>()       = {} bytes", align_of::<f64>());
    println!("align_of::<Miles>()     = {} bytes", align_of::<Miles>());

    // 结论验证：Miles 结构体与基础类型 f64 占据完全相同的内存大小与对齐方式
    assert_eq!(size_of::<f64>(), size_of::<Miles>());
    assert_eq!(align_of::<f64>(), align_of::<Miles>());
}