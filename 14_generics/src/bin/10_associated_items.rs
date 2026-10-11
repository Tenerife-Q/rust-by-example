// src/bin/10_associated_items.rs
//
// 14.9 Associated items (关联项) & 14.9.1 Associated types (关联类型)
//
// 本代码文件包含了：
// 1. 【历史报错 E0034 原因详解】：为何重名方法会导致编译器冲突？
// 2. 【从普通泛型到关联类型的演进剖析】：为什么关联类型能消除“泛型污染”？
// 3. 【现实案例 1：容器数值差值计算】：对比冗余签名与极简签名。
// 4. 【现实案例 2：手机与充电嘴】：以现实物理逻辑讲解“输入多态”与“固化属性”的差异。
// 5. 【深度扩展注释：编译器的视角与两者的本质区别、特殊形态归属及核心应用场景】

// ============================================================================
// 【深度剖析 1】：初始代码报错 E0034 的底层原理
// ============================================================================
// 报错原因：Rust 的方法决议（Method Resolution）依赖 Trait 的上下文。
// 当同一个类型（如 Container）同时实现了两个 Trait，且这两个 Trait 拥有完全同名的函数
// （如 contains, first, last），直接使用 `container.first()` 点号语法时，
// 编译器在作用域内找不到唯一的候选者（Candidate），从而报 E0034 歧义错误。
//
// 解决方案：
// - 方案 A（显式消除歧义）：使用完全限定语法 `Contains::first(&container)`；
// - 方案 B（重命名隔离）：在教学演示中，将泛型 Trait 的方法更名为 `first_generic` 等。
// ============================================================================

struct Container(i32, i32);

// ============================================================================
// 【核心本质讲解：编译器的泛型传染与“选择权归属”】
// ============================================================================
// 1. 为什么泛型会层层调用越来越多（泛型污染的编译器本质）？
//    - 在普通泛型 Trait 中，由于类型参数是开放给外部的，编译器在编译时必须对每一个
//      不同的泛型组合进行“单态化”（Monomorphization，生成对应类型的机器码）。
//    - 这导致如果函数 A 调用函数 B，函数 B 调用 Trait 方法，只要底层 Trait 带了泛型，
//      这个泛型参数就必须像“传染病”一样，一路向外穿透到函数 B、函数 A 乃至整个调用链的顶端，
//      迫使每一层都写上一堆 `<A, B, C>`。
//
// 2. “选择权交给调用者” vs “选择权交给实现者”：
//    - 普通泛型 Trait（如 `ContainsGeneric<A, B>`）：【选择权在调用者】。
//      调用者想传什么类型就传什么类型，同一个结构体可以拥有无数套实现。
//    - 关联类型 Trait（如 `trait Contains { type A; type B; }`）：【选择权在实现者】。
//      当你在 `impl` 块中写下 `type A = i32;` 时，实现者直接把类型“焊死”了，外界无权选择。
//      编译器因此得知：该类型对应的关联项是唯一的，从而彻底斩断了泛型向外传染的链条。
//
// 3. 关联类型是普通泛型的“特殊应用场景”吗？
//    - 是的，从类型理论上讲，关联类型可以看作是**被约束收敛、绑定到特定实现者身上的泛型特例**。
//      它本质上也是泛型的一种（把类型作为参数），但它把原本开放给全局的“自由参数”变成了只能由实现者
//      内部决定的“1对1固化属性”，从而换取了极高的代码内聚性和干净的函数签名。
//
// 4. 核心应用场景总结：
//    - 普通泛型场景：当一个类型需要支持“同一个行为对应多种不同输入/输出组合”时（例如标准库的 `From<T>`，
//      一个类型可以从 i32 转，也可以从 String 转）。
//    - 关联类型场景：当某个组件与内部产出/属性存在严格的“1对1固有绑定关系”时（例如迭代器 `Iterator` 
//      必然产出唯一的 `Item`，手机必然绑定唯一的 `Plug` 充电口）。
// ============================================================================

// ============================================================================
// 【理论对比】：容器场景 —— 普通泛型 Trait vs 关联类型 Trait
// ============================================================================

/// 1.1 传统泛型 Trait（痛点演示）
/// 缺点：Trait 携带了泛型参数 <A, B>。
/// 编译器会认为：同一个 Container 理论上可以实现 ContainsGeneric<i32, i32>，
/// 也可以实现 ContainsGeneric<String, bool> 等无限多种特化版本。
pub trait ContainsGeneric<A, B> {
    fn contains_generic(&self, number_1: &A, number_2: &B) -> bool;
    fn first_generic(&self) -> i32;
    fn last_generic(&self) -> i32;
}

impl ContainsGeneric<i32, i32> for Container {
    fn contains_generic(&self, number_1: &i32, number_2: &i32) -> bool {
        (&self.0 == number_1) && (&self.1 == number_2)
    }

    fn first_generic(&self) -> i32 {
        self.0
    }

    fn last_generic(&self) -> i32 {
        self.1
    }
}

/// 痛点呈现：
/// 编写差值计算函数时，由于 Trait 是泛型 ContainsGeneric<A, B>，
/// 函数签名不得不显式把内部的 A 和 B 全部爆破暴露到外层泛型列表中：`<A, B, C>`！
/// 这就是典型的“泛型污染”（Generic Pollution）。
pub fn difference_generic<A, B, C>(container: &C) -> i32
where
    C: ContainsGeneric<A, B>,
{
    container.last_generic() - container.first_generic()
}

/// 1.2 关联类型 Trait（优雅解法）
/// 优势：使用 `type` 关键字将 A 和 B 声明为 Trait 内部的“关联类型”（Associated Types）。
/// 含义：关联类型是实现者的“固有属性”，实现 Trait 时必须直接绑定类型！
pub trait Contains {
    type A;
    type B;

    fn contains(&self, number_1: &Self::A, number_2: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl Contains for Container {
    // 在 impl 时将关联类型绑定为具体的 i32，此后 Container 对应的 A 和 B 唯一固定！
    type A = i32;
    type B = i32;

    fn contains(&self, number_1: &i32, number_2: &i32) -> bool {
        (&self.0 == number_1) && (&self.1 == number_2)
    }

    fn first(&self) -> i32 {
        self.0
    }

    fn last(&self) -> i32 {
        self.1
    }
}

/// 优势呈现：
/// 函数签名极简！调用方只需要关心“参数是一个实现了 Contains 的容器 C”，
/// 完全不需要在函数头声明 C 内部到底装了什么类型。签名干净利落：`<C: Contains>`。
pub fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

// ============================================================================
// 【深度剖析 2】：现实物理案例 —— 手机与充电接口 (Chargeable)
// ============================================================================
// 场景理解：
// 如果把“充电嘴 Plug”写成 Trait 泛型 `Chargeable<Plug>`：
// 意味着某个手机可能同时支持 TypeC、Lightning、无线充等多种插入方式（输入多态）。
// 充电函数必须写成：`fn charge_device<P, D>(device: D, plug: P) where D: Chargeable<P>`
//
// 但对于特定型号（如 IPhone15），出厂时它的物理接口就已经唯一确定了（TypeC）。
// 使用关联类型：`trait Chargeable { type Plug; }`
// 表达：充电接口是该手机型号的“固化属性”。
// 充电函数只需写成：`fn charge_device<D: Chargeable>(device: D, plug: D::Plug)`！

pub struct TypeC;
pub struct Lightning;

pub struct IPhone15;

/// 使用关联类型表达固化物理接口
pub trait Chargeable {
    type Plug;

    fn charge(&self, plug: &Self::Plug);
}

impl Chargeable for IPhone15 {
    type Plug = TypeC; // 出厂指定：IPhone15 内部绑定唯一的 TypeC 接口

    fn charge(&self, _plug: &Self::Plug) {
        println!("IPhone15 正在通过专属的 TypeC 接口进行高效充电...");
    }
}

/// 统一充电通用函数：不需要关心具体的 Plug 是什么，直接利用关联类型 D::Plug 即可！
pub fn start_charging<D: Chargeable>(device: &D, plug: &D::Plug) {
    device.charge(plug);
}

// ============================================================================
// Main 测试与运行
// ============================================================================

fn main() {
    let number_1 = 3;
    let number_2 = 10;
    let container = Container(number_1, number_2);

    println!("=================== 1. 容器测试（传统泛型 vs 关联类型） ===================");

    // 传统泛型 Trait 测试
    let is_contained_gen = container.contains_generic(&number_1, &number_2);
    let diff_gen = difference_generic(&container);
    println!("Contains (Generic Check): {}", is_contained_gen);
    println!("Difference (Generic Trait 签名 <A, B, C>): {}", diff_gen);

    // 关联类型 Trait 测试
    let is_contained_assoc = container.contains(&number_1, &number_2);
    let diff_assoc = difference(&container);
    println!("Contains (Associated Check): {}", is_contained_assoc);
    println!("Difference (Associated Trait 签名 <C>): {}", diff_assoc);

    assert_eq!(diff_gen, diff_assoc);

    println!("\n=================== 2. 现实案例测试（手机与充电器） ===================");
    let phone = IPhone15;
    let my_cable = TypeC;

    // 自动推导并触发专属充电逻辑
    start_charging(&phone, &my_cable);

    println!("\n总结：关联类型将类型的内部参数变成了‘固有属性’，成功消除了泛型函数的参数污染！");
}

/*
// src/bin/10_associated_items.rs
//
// 14.9 Associated items (关联项) & 14.9.1 Associated types (关联类型)

struct Container(i32, i32);

// ==========================================
// 1. 传统泛型 Trait (Problem)
// ==========================================
pub trait ContainsGeneric<A, B> {
    fn contains(&self, number_1: &A, number_2: &B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl ContainsGeneric<i32, i32> for Container {
    fn contains(&self, number_1: &i32, number_2: &i32) -> bool {
        (&self.0 == number_1) && (&self.1 == number_2)
    }

    fn first(&self) -> i32 {
        self.0
    }

    fn last(&self) -> i32 {
        self.1
    }
}

pub fn difference_generic<A, B, C>(container: &C) -> i32
where
    C: ContainsGeneric<A, B>,
{
    container.last() - container.first()
}

// ==========================================
// 2. 关联类型 Trait (Solution)
// ==========================================
pub trait Contains {
    type A;
    type B;

    fn contains(&self, number_1: &Self::A, number_2: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl Contains for Container {
    type A = i32;
    type B = i32;

    fn contains(&self, number_1: &i32, number_2: &i32) -> bool {
        (&self.0 == number_1) && (&self.1 == number_2)
    }

    fn first(&self) -> i32 {
        self.0
    }

    fn last(&self) -> i32 {
        self.1
    }
}

pub fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

fn main() {
    let number_1 = 3;
    let number_2 = 10;
    let container = Container(number_1, number_2);

    println!("\n--- 消除同名方法歧义演示 ---");
    // 使用完全限定语法调用 Contains Trait 的方法
    println!(
        "Does container contain {} and {}: {}",
        &number_1,
        &number_2,
        Contains::contains(&container, &number_1, &number_2)
    );
    println!("First number: {}", Contains::first(&container));
    println!("Last number: {}", Contains::last(&container));

    // 计算差值
    let diff1 = difference_generic(&container);
    let diff2 = difference(&container);
    println!("The difference (generic): {}", diff1);
    println!("The difference (associated): {}", diff2);

    assert_eq!(diff1, diff2);
}
*/