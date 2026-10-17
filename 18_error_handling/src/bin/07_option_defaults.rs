// ==============================================================================
// 章节：18.3.4 Unpacking options and defaults (对应 PDF Page 15-17)
// 
// 【核心机制精读总结】：
// 1. 急切求值 (Eager Evaluation) vs 惰性求值 (Lazy Evaluation):
//    - or(opt_b): 急切求值。无论 opt_a 是否为 Some，括号内的 opt_b 都会被立即计算，
//      且 opt_b 的所有权会被立即 Move 进 or() 函数！后续不能再使用 opt_b。
//    - or_else(|| opt_b): 惰性求值。备选逻辑被闭包保护，只有当 opt_a 确实为 None 时，
//      闭包才会被执行！避免了高开销函数的无谓计算与不必要的变量所有权转移。
// 
// 2. 外部值保留 vs 原地突变 (In-Place Mutation):
//    - or / or_else: 产生一个全新的 Option，原 Option 变量不受修改。
//    - get_or_insert(v): 要求自身为可变引用 &mut Option<T>。若为 None，直接在原地
//      修改原变量的值为 Some(v)，并返回内部值的可变借用 &mut T（急切求值）。
//    - get_or_insert_with(|| v): 原地修改的惰性版本。
// ==============================================================================

#[derive(Debug, PartialEq, Clone)]
enum Fruit {
    Apple,
    Orange,
    #[allow(dead_code)]
    Banana,
    Kiwi,
    Lemon,
}

fn main() {
    println!("=== 1. or() 的急切求值与所有权转移陷阱 (PDF Page 15) ===");
    let apple = Some(Fruit::Apple);
    let orange = Some(Fruit::Orange);
    let no_fruit: Option<Fruit> = None;

    // 链式调用 or: no_fruit 为 None，因此降级拿到 orange；
    // 关键陷阱：即便此时已经拿到了 orange，后面的 .or(apple) 依然会被“急切求值”！
    // 这意味着 apple 的所有权已经被移交进了 or() 内部！
    let first_available = no_fruit.or(orange).or(apple);
    println!("  最终选出的水果: {:?}", first_available); // Some(Fruit::Orange)

    // 【避坑证明】：如果取消下面这行注释，编译器将直接报错借用检查失败！
    // 错误原因：use of moved value: `apple`
    // println!("试图再次打印 apple: {:?}", apple);

    println!("\n=== 2. or_else() 的惰性计算保护机制 (PDF Page 16) ===");
    let no_fruit_again: Option<Fruit> = None;

    // 定义两个带打印提示的生成闭包，用来观测执行时机
    let get_kiwi_fallback = || {
        println!("  [闭包执行] 正在准备猕猴桃 (Kiwi) 作为备选...");
        Some(Fruit::Kiwi)
    };

    let get_lemon_fallback = || {
        println!("  [闭包执行] 正在准备柠檬 (Lemon) 作为备选...");
        Some(Fruit::Lemon)
    };

    // 执行惰性链式调用：
    // no_fruit_again 是 None -> 触发 get_kiwi_fallback，成功拿到 Some(Kiwi)
    // 既然已经拿到了值，下一个 or_else 内部的 get_lemon_fallback 就彻底被短路，绝不执行！
    let chosen_fruit = no_fruit_again
        .or_else(get_kiwi_fallback)
        .or_else(get_lemon_fallback);

    println!("  最终选出的水果: {:?}", chosen_fruit);

    println!("\n=== 3. get_or_insert() 的原地突变机制 (PDF Page 16 下半部) ===");
    let mut my_fruit: Option<Fruit> = None;
    let fallback_apple = Fruit::Apple;

    // get_or_insert 原地修改 my_fruit，并返回内部值的 &mut Fruit
    let inserted_ref = my_fruit.get_or_insert(fallback_apple);
    println!("  插入后返回的内部引用: {:?}", inserted_ref);
    println!("  被原地修改后的宿主变量 my_fruit: {:?}", my_fruit);

    // 【所有权证明】：fallback_apple 此时已被移动到 my_fruit 中，无法再使用：
    // println!("{:?}", fallback_apple); // 编译报错：use of moved value

    println!("\n=== 4. get_or_insert_with() 的惰性原地突变 (PDF Page 17) ===");
    let mut empty_slot: Option<Fruit> = None;
    let produce_lemon = || {
        println!("  [闭包生产] 原变量为空，现场采摘柠檬！");
        Fruit::Lemon
    };

    // 第一次调用：empty_slot 为空，闭包被触发
    let ref1 = empty_slot.get_or_insert_with(produce_lemon);
    println!("  首次结果: {:?}", ref1);

    // 第二次调用：此时 empty_slot 已经拥有 Some(Lemon)，闭包绝不会被再次调用！
    let ref2 = empty_slot.get_or_insert_with(|| {
        println!("  [此闭包绝不会执行]");
        Fruit::Banana
    });
    println!("  二次结果（保持原样）: {:?}", ref2);

    println!("\n=== 07_option_defaults 运行完毕 ===");
}