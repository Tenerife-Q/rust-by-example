// ==============================================================================
// 章节：18.3.2 Combinators: map (对应 PDF Page 9-11)
// 
// 【核心机制精读总结】：
// 1. 组合子理念：
//    map 是 Functor（函子）概念的落地。它允许我们在不拆开 Option 盒子的前提下，
//    对盒子内的值进行投影变换：Some(T) -> Some(U)，而 None -> None 保持不变。
// 
// 2. 语法签名拆解：
//    pub fn map<U, F>(self, f: F) -> Option<U>
//    where F: FnOnce(T) -> U
//    - self 是按值捕获（Move），会消耗原 Option 的所有权；
//    - 闭包返回裸类型 U，map 会自动重新将其封入 Some(U)。
// 
// 3. 链式管道流 (Chaining Pipelines)：
//    多个 map() 可以无缝串联。中间任意一步如果是 None，后续所有闭包都不会被执行，
//    整体保持 None 直达终点，从而免去了层层嵌套的 match 模板代码。
// ==============================================================================

#[allow(dead_code)]
#[derive(Debug)]
enum Food {
    Apple,
    Carrot,
    Potato,
}

#[derive(Debug)]
struct Peeled(Food);

#[derive(Debug)]
struct Chopped(Food);

#[derive(Debug)]
struct Cooked(Food);

// --- 阶段 A：传统 match 方式（样板代码极其冗余） ---

fn peel_cumbersome(food: Option<Food>) -> Option<Peeled> {
    match food {
        Some(f) => Some(Peeled(f)),
        None => None,
    }
}

fn chop_cumbersome(peeled: Option<Peeled>) -> Option<Chopped> {
    match peeled {
        Some(Peeled(f)) => Some(Chopped(f)),
        None => None,
    }
}

// --- 阶段 B：使用 map() 简化单个处理步骤 ---

fn cook(chopped: Option<Chopped>) -> Option<Cooked> {
    // 闭包匹配 Chopped 元组结构体，将其转换为 Cooked，map 会自动套上 Some(...)
    chopped.map(|Chopped(food)| Cooked(food))
}

// --- 阶段 C：高阶链式流水线（函数式核心精髓） ---

/// 将去皮、切块、烹饪三个步骤串成一条连续的数据处理管道
fn process(food: Option<Food>) -> Option<Cooked> {
    food.map(|f| Peeled(f))
        .map(|Peeled(f)| Chopped(f))
        .map(|Chopped(f)| Cooked(f))
    // 提示：Rust 中元组结构体本身就是构造函数，上述闭包也可极简写为：
    // food.map(Peeled).map(|Peeled(f)| Chopped(f)).map(|Chopped(f)| Cooked(f))
}

/// 打印最终的就餐结果
fn eat(food: Option<Cooked>) {
    match food {
        Some(food) => println!("  [享用美食] 太好吃了！今天吃到了: {:?}", food),
        None => println!("  [饥肠辘辘] 糟糕，没有任何可以下咽的食物！"),
    }
}

fn main() {
    println!("=== 1. 使用嵌套函数逐层处理 (Apple) ===");
    let apple = Some(Food::Apple);
    // 逐层嵌套调用：cook(chop(peel(...)))
    let cooked_apple = cook(chop_cumbersome(peel_cumbersome(apple)));
    eat(cooked_apple);

    println!("\n=== 2. 使用链式 process() 流水线处理 (Carrot) ===");
    let carrot = Some(Food::Carrot);
    let cooked_carrot = process(carrot);
    eat(cooked_carrot);

    println!("\n=== 3. 验证空缺传递特性 (None) ===");
    let potato: Option<Food> = None;
    // 当输入为 None 时，process 内部的所有 map 都会直接短路，闭包完全不触发
    let cooked_potato = process(potato);
    eat(cooked_potato);

    println!("\n=== 05_option_map 运行完毕 ===");
}