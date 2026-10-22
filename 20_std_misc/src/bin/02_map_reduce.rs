// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：在多线程中传递数据，极易引发“数据竞争（Data Race）”（即多个线程
//    同时读写同一块内存）。在 C/C++ 中，这通常需要加锁（Mutex/RwLock）来解决，容易死锁。
// 2. 官方设计初衷：利用所有权和借用规则（别名规则：一个可变引用 XOR 多个只读引用）。
//    只要跨线程传递的是“只读引用”，且生命周期足够长（'static），就能天生免疫数据竞争，完全不用加锁！
// 3. 底层运作（慢动作）：
//    - Map 阶段：利用迭代器将大字符串切分为小块 `&str`。由于原字符串是字面量，
//      所以这些切片的生命周期是 `'static`。这完美满足了 `thread::spawn` 的要求。
//    - 线程内计算：通过链式迭代器 `.chars().map().sum()`，利用 CPU 寄存器极速完成局部求和。
//    - Reduce 阶段：主线程通过 `join` 收集所有子线程的局部结果，再合并出最终结果。
// 4. 工业界怎么用：此例展现了经典的分治策略。实际工业界中，为了防止用户输入过大数据
//    导致 spawn 成千上万个 OS 线程（OS 会被压垮），通常会使用 `rayon` 库进行数据并行，
//    它底层维护了一个高效的工作窃取（Work-stealing）线程池，而不是傻傻地为每个块建新线程。
// ==============================================================================

use std::thread;

// // This is the `main` thread
// 这是 `main` 线程
fn main() {
    // // This is our data to process.
    // 我们要处理的数据。注意，这是一个字符串字面量，它的内存直接硬编码在编译出的二进制文件的只读数据段（.rodata）中。
    // 因此，它的类型是隐式的 `&'static str`（生命周期贯穿程序始末）。
    let data = "86967897737416471853297327050364959
                11861322575564723963297542624962850
                70856234701860851907960690014725639
                38397966707106094172783238747669219
                52380795257888236525459303330302837
                58495327135744041048897885734297812
                69920216438980873548808413720956532
                16278424637452589860345374828574668";

    // // Make a vector to hold the child-threads which we will spawn.
    // 用来存放子线程句柄的动态数组
    let mut children = vec![];

    // /***********************************************************************
    //  * "Map" phase
    //  *
    //  * Divide our data into segments, and apply initial processing
    //  ***********************************************************************/

    // // split our data into segments for individual calculation
    // // each chunk will be a reference (&str) into the actual data
    // 【底层剥丝抽茧】：
    // `split_whitespace()` 返回一个按空白字符分割的迭代器，产出的每个元素都是 `&str`。
    // 因为 `data` 是 `&'static str`，所以拆出来的每个子串 `chunked_data` 也都是 `&'static str`。
    let chunked_data = data.split_whitespace();

    // // Iterate over the data segments.
    // // .enumerate() adds the current loop index to whatever is iterated
    // // the resulting tuple "(index, element)" is then immediately
    // // "destructured" into two variables, "i" and "data_segment" with a
    // // "destructuring assignment"
    // `enumerate()` 为迭代器增加索引。这里利用了“解构赋值”，直接拿到索引 `i` 和数据段 `data_segment`。
    for (i, data_segment) in chunked_data.enumerate() {
        println!("data segment {} is \"{}\"", i, data_segment);

        // // Process each data segment in a separate thread
        // //
        // // spawn() returns a handle to the new thread,
        // // which we MUST keep to access the returned value
        // //
        // // 'move || -> u32' is syntax for a closure that:
        // // * takes no arguments ('||')
        // // * takes ownership of its captured variables ('move') and
        // // * returns an unsigned 32-bit integer ('-> u32')
        // //
        // // Rust is smart enough to infer the '-> u32' from
        // // the closure itself so we could have left that out.
        // 【编译器脱糖机制】：
        // 这里 `move` 捕获了外层的 `i` (usize) 和 `data_segment` (&'static str)。
        // 这两者底层其实都只是一些数值（`&str` 本质上是一个胖指针：包含内存地址和长度信息）。
        // 它们完美满足了 `Send`（可跨线程发送）和 `'static`（不会悬垂）的约束，因此多线程极为安全！
        children.push(thread::spawn(move || -> u32 {
            // // Calculate the intermediate sum of this segment:
            let result = data_segment
                // // iterate over the characters of our segment..
                .chars()                     // 把字符串打散成 char 迭代器
                // // .. convert text-characters to their number value.
                // 将字符转为 u32，如果不是数字就 panic
                .map(|c| c.to_digit(10).expect("should be a digit"))
                // // .. and sum the resulting iterator of numbers
                .sum();                      // 将所有数字求和

            // // println! locks stdout, so no text-interleaving occurs
            // 标准库的 println! 宏底层隐式地获取了标准输出流的一把全局锁，
            // 确保不同线程的打印结果不会出现字母乱序交叠（text-interleaving）。
            println!("processed segment {}, result={}", i, result);

            // // "return" not needed, because Rust is an "expression language"
            // // last evaluated expression in each block is automatically its result
            // Rust 是面向表达式的语言，尾部不加分号，即代表作为返回值。
            result
        }));
    }

    // /***********************************************************************
    //  * "Reduce" phase
    //  *
    //  * Collect our intermediate results, and combine them into a final result
    //  ***********************************************************************/

    // // combine each thread's intermediate results into a single final sum.
    // //
    // // we use the "turbofish" ::<> to provide sum() with a type hint.
    // 【底层慢动作拆解】：
    // 1. `children.into_iter()` 获取 `Vec` 的所有权，把句柄一个个吐出来。
    // 2. `map(|c| c.join().unwrap())` 阻塞等待每个线程结束，并解包拿出返回的 `u32` 结果。
    // 3. `.sum::<u32>()` 把所有子线程的总和再加在一起。
    // 这里使用了“比目鱼语法（turbofish）” `::<u32>` 来告诉编译器最终求和的类型是 u32，
    // 以帮助编译器完成在泛型推断上缺失的最后一环。
    let final_result = children.into_iter().map(|c| c.join().unwrap()).sum::<u32>();

    println!("Final sum result: {}", final_result);
}