// ==============================================================================
// 章节：18.6 Iterating over Results (对应 PDF Page 37-38)
// 
// 【核心机制精读总结】：
// 在对集合执行迭代映射（Iterator::map）时，每个元素的处理都可能产生 Result。
// Rust 提供了四种截然不同的业务应对策略：
// 
// 策略 1: 忽略失败，只留成功（filter_map + .ok()）
//         适合容错率高的场景（如日志清洗，坏数据直接丢弃）。
// 
// 策略 2: 收集错误旁路，同时保留成功值（filter_map + map_err 闭包副作用）
//         在不中断主流程的前提下，将所有错误项存入外部专门的 errors 数组。
// 
// 策略 3: 全有或全无 / 遇到第一个错误就全面崩溃（collect 的神奇魔法）
//         Result 实现了 FromIterator 特征：
//         可以将迭代器中的序列 Vec<Result<T, E>> 聚合转换反转为 Result<Vec<T>, E>！
//         只要有一个 Err，立即短路停止整个迭代！
// 
// 策略 4: 分流划分（partition(Result::is_ok)）
//         一刀两断：将原始数据拆分成两个独立的 Vector，一个全存 Ok，一个全存 Err。
// ==============================================================================

fn main() {
    let raw_strings = vec!["42", "tofu", "93", "999", "18"];

    println!("=== 策略 1: 忽略失败项，仅提取成功数据 (filter_map) ===");
    // .ok() 将 Result<T, E> 变为 Option<T>（丢弃 Err），filter_map 自动过滤掉 None
    let valid_numbers: Vec<i32> = raw_strings
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();
    println!("  仅成功项: {:?}\n", valid_numbers); // [42, 93, 999, 18]




    println!("=== 策略 2: 提取成功值，同时在侧边收集错误 (map_err 旁路) ===");
    let mut recorded_errors = vec![];
    // 故意使用 u8（0~255），使得 "999" 会溢出产生错误，"tofu" 产生格式错误
    let collected_u8s: Vec<u8> = raw_strings
        .iter()
        .map(|s| s.parse::<u8>())
        .filter_map(|r| r.map_err(|e| recorded_errors.push(e)).ok())
        .collect();
    println!("  成功解析的 u8 列表: {:?}", collected_u8s); // [42, 93, 18]
    println!("  旁路收集到的错误列表 (共 {} 项):", recorded_errors.len());
    for (idx, err) in recorded_errors.iter().enumerate() {
        println!("    [{}] {}", idx + 1, err);
    }
    println!();




    println!("=== 策略 3: 全有或全无，遇错立即彻底中断 (collect 泛型反转) ===");
    let test_set = vec!["tofu", "93", "18"];
    // 关键魔法：显式指定类型 Result<Vec<i32>, _>
    // collect 会自动在遇到第一个 Err 时停止迭代，将整个结果打包为 Err！
    let all_or_nothing: Result<Vec<i32>, _> = test_set
        .iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("  全有或全无判定结果: {:?}\n", all_or_nothing); // Err(ParseIntError { ... })



    
    println!("=== 策略 4: 数据分流，完美保留成功与失败两拨结果 (partition) ===");
    // partition 根据谓词函数的 true/false 将流分成两半
    let (success_results, failure_results): (Vec<_>, Vec<_>) = raw_strings
        .iter()
        .map(|s| s.parse::<u8>())
        .partition(Result::is_ok);

    // 将各自的 Result 拆包
    let final_numbers: Vec<u8> = success_results.into_iter().map(Result::unwrap).collect();
    let final_errors: Vec<_> = failure_results.into_iter().map(Result::unwrap_err).collect();

    println!("  分流后的成功列表: {:?}", final_numbers);
    println!("  分流后的错误列表: {:?}", final_errors);

    println!("\n=== 19_iterating_results 验证完成，全章代码全部跑通！ ===");
}