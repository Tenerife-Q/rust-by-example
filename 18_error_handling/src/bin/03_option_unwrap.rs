// ==============================================================================
// 章节：18.3 Option & unwrap (对应 PDF Page 5-6)
// 
// 【核心机制精读总结】：
// 1. 类型安全哲学：
//    Rust 没有 null 指针。可选值必须用标准库枚举 Option<T> (Some(T) / None) 表达。
//    编译器会强制要求调用者处理 None 分支，彻底根绝空指针隐患。
// 
// 2. 内存优化 (Null Pointer Optimization):
//    对于引用类型（如 Option<&str>、Option<Box<T>>），编译器会利用指针不可能为 0 的特性，
//    把 0x0 内部映射为 None，使得 Option<&str> 与裸指针占用完全相同的内存字节数（零成本抽象）。
// 
// 3. 处理模式对比：
//    - 显式匹配 (match)：模式穷尽，优雅控制每一种分支走向，生产环境首选。
//    - 隐式解包 (unwrap / expect)：遇到 None 直接触发不可恢复的 panic!。
//      unwrap 产生的报错极为晦涩；expect 允许附加语义上下文，便于快速排障。
// ==============================================================================

/// 范式 1：显式安全处理（Pattern Matching）
/// 面对可能缺失的 Option<&str>，通过 match 表达式穷尽所有分支，绝不崩溃
fn give_adult(drink: Option<&str>) {
    // 使用模式匹配分别解构 Some 内部数据和 None 情况
    match drink {
        Some("lemonade") => println!("  [give_adult] 柠檬水？太甜了，拒绝饮用。"),
        Some(inner) => println!("  [give_adult] 正在享用 {}，味道真不错。", inner),
        None => println!("  [give_adult] 没有提供饮料？好吧，无所谓。"),
    }
}

/// 范式 2：隐式危险解包（unwrap / expect）
/// 适用于原型开发或明确保证有值的情形。若遇到 None，将直接触发 panic!
fn drink_risky(drink: Option<&str>) {
    // unwrap() 在遇到 None 时会直接触发 panic，导致当前线程终止
    // 工业规范提示：若必须使用，建议改用 .expect("期望提供饮品，但收到了 None")
    let inside = drink.expect("CRITICAL: 服务员必须提供某种饮料，不能为空！");

    if inside == "lemonade" {
        panic!("AAAaaaaa!!!! 我喝到了高糖柠檬水！");
    }

    println!("  [drink_risky] 我喜欢喝 {}！", inside);
}

fn main() {
    println!("=== 1. 测试显式 match 处理流程（完全健壮，从不崩溃） ===");
    let water = Some("water");
    let lemonade = Some("lemonade");
    let void: Option<&str> = None;

    give_adult(water);
    give_adult(lemonade);
    give_adult(void);

    println!("\n=== 2. 测试隐式解包流程（正常分支） ===");
    let coffee = Some("coffee");
    drink_risky(coffee);

    println!("\n=== 3. 测试隐式解包异常分支（故意传入 None 观察 expect 的 panic 现场） ===");
    // 在子线程运行，防止主测试直接退出
    let nothing: Option<&str> = None;
    let handle = std::thread::spawn(move || {
        drink_risky(nothing);
    });

    // 捕获子线程崩溃现场
    if let Err(e) = handle.join() {
        println!("  [主线程监控] 成功捕获到 drink_risky 内部由 expect 触发的 panic！");
        if let Some(msg) = e.downcast_ref::<String>() {
            println!("  [崩溃详细日志]: {}", msg);
        } else if let Some(msg) = e.downcast_ref::<&str>() {
            println!("  [崩溃详细日志]: {}", msg);
        }
    }

    println!("\n=== 03_option_unwrap 演示完成 ===");
}