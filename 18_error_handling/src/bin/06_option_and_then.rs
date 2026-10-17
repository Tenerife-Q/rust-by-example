// ==============================================================================
// 章节：18.3.3 Combinators: and_then (对应 PDF Page 12-14)
// 
// 【核心机制精读总结】：
// 1. 痛点根源（为什么需要 and_then）：
//    如果一个变换函数自身就返回 Option<U>（即该操作本身可能会失败）：
//    - 若使用 map(fn)，返回值会被再次包裹，变成嵌套的 Option<Option<U>>；
//    - 这种双重嵌套不仅类型丑陋，而且无法直接传入下游接受 Option<U> 的函数。
// 
// 2. 扁平化映射 (FlatMap 原型)：
//    pub fn and_then<U, F>(self, f: F) -> Option<U>
//    where F: FnOnce(T) -> Option<U>
//    - 若 self 是 Some(t)，则调用 f(t)，并直接把 f(t) 的结果作为产出（不再套第二层 Some）；
//    - 若 self 是 None，直接返回 None。
// 
// 3. 替代方案对比：
//    `opt.and_then(f)` 在逻辑上等价于 `opt.map(f).flatten()`。
//    and_then 将映射与降维合二为一，是单子（Monad）在 Rust 里的标准展现。

// 闭包 |x| 返回的是普通值（不会产生 Option/Result）：
// T  ----->  U                  ===>  必须用 .map()

// 闭包 |x| 自身也会返回盒子（该步骤本身也可能失败）：
// T  ----->  Option<U>          ===>  必须用 .and_then()
// T  ----->  Result<U, E>       ===>  必须用 .and_then()
// ==============================================================================

#[allow(dead_code)]
#[derive(Debug, PartialEq)]
enum Food {
    CordonBleu, // 蓝带猪排
    Steak,      // 牛排
    Sushi,      // 寿司
}

#[derive(Debug)]
enum Day {
    Monday,
    Tuesday,
    Wednesday,
}

/// 检查是否有该菜品的食材（没有寿司的食材）
fn have_ingredients(food: Food) -> Option<Food> {
    match food {
        Food::Sushi => {
            println!("    [食材检查] 缺少刺身级鲜鱼，无法制作寿司！");
            None
        }
        _ => Some(food),
    }
}

/// 检查是否有该菜品的食谱（没有蓝带猪排的菜谱）
fn have_recipe(food: Food) -> Option<Food> {
    match food {
        Food::CordonBleu => {
            println!("    [食谱检查] 丢失了蓝带猪排的秘制配方，无法烹饪！");
            None
        }
        _ => Some(food),
    }
}

// --- 方案 1：使用传统 match 嵌套表达两个步骤 ---
fn cookable_v1(food: Food) -> Option<Food> {
    match have_recipe(food) {
        None => None,
        Some(food_with_recipe) => have_ingredients(food_with_recipe),
    }
}

// --- 方案 2：使用 map 产生嵌套后，手动使用 flatten() 压平 ---
fn cookable_v2(food: Food) -> Option<Food> {
    // have_recipe(food) 返回 Option<Food>
    // .map(have_ingredients) 会返回 Option<Option<Food>>
    // .flatten() 将外层 Option 消除，变为 Option<Food>
    have_recipe(food).map(have_ingredients).flatten()
}

// --- 方案 3：工业界推荐范式 —— 使用 and_then 一步到位 ---
fn cookable_v3(food: Food) -> Option<Food> {
    // 语义：先检查食谱，如果有食谱，则“紧接着”（and_then）检查食材
    have_recipe(food).and_then(have_ingredients)
}

fn eat(food: Food, day: Day) {
    println!("准备在 {:?} 烹饪并品尝 {:?}:", day, food);
    match cookable_v3(food) {
        Some(f) => println!("  -> [成功] 太棒了！在 {:?} 我们可以享用 {:?}！", day, f),
        None => println!("  -> [失败] 遗憾，我们在 {:?} 吃不到这道菜了。", day),
    }
}

fn main() {
    println!("=== 1. 验证三种实现方案逻辑等价性 ===");
    // 对牛排测试（食谱、食材俱全）
    assert_eq!(cookable_v1(Food::Steak), Some(Food::Steak));
    assert_eq!(cookable_v2(Food::Steak), Some(Food::Steak));
    assert_eq!(cookable_v3(Food::Steak), Some(Food::Steak));
    println!("三种方案测试一致，逻辑健全！\n");

    println!("=== 2. 实战场景模拟 ===");
    let (cordon_bleu, steak, sushi) = (Food::CordonBleu, Food::Steak, Food::Sushi);

    // 星期一：蓝带猪排（失败点：没有食谱）
    eat(cordon_bleu, Day::Monday);

    println!();
    // 星期二：牛排（成功点：食谱与食材兼备）
    eat(steak, Day::Tuesday);

    println!();
    // 星期三：寿司（失败点：有食谱，但缺少食材）
    eat(sushi, Day::Wednesday);

    println!("\n=== 06_option_and_then 运行完毕 ===");
}