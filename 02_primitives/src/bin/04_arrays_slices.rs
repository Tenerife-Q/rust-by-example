// ch02_primitives/src/bin/04_arrays_slices.rs
use std::mem; // 引入 std::mem 模块，用于获取类型或值的内存大小

// 该函数接收一个切片引用 &[i32] (胖指针: 占用 16 字节)
fn analyze_slice(slice: &[i32]) {
    println!("First element of the slice: {}", slice[0]);
    println!("The slice has {} elements", slice.len());
}

fn main() {
    // 1. 定长数组初始化
    let xs: [i32; 5] = [1, 2, 3, 4, 5];
    let ys: [i32; 500] = [0; 500]; // 500 个 0

    // 2. 数组占用的栈内存大小 (字节)
    println!("Array xs occupies {} bytes", mem::size_of_val(&xs)); // 5 * 4 = 20 字节

    // 3. 数组隐式借用/强转为切片 (Deref Coercion)
    println!("Borrow the whole array as a slice:");
    analyze_slice(&xs); // &xs ([i32; 5]) 自动隐式借用强转为 &[i32] 切片

    // 4. 切片可以指向数组的区间 [start..end) - 左闭右开
    println!("Borrow a section of the array as a slice:");
    analyze_slice(&ys[1..4]); // 包含 ys[1], ys[2], ys[3]，长度为 3

    // 5. 使用 .get() 安全地访问数组与模式匹配
    println!("\n--- 安全访问演示 ---");
    for i in 0..xs.len() + 1 { // 故意走到 xs.len()，即索引 5 (越界)
        match xs.get(i) {
            // xs.get(i) 返回 Option<&i32>。
            // 匹配成功时 xval 的类型为 &i32；println! 会自动执行解引用打印值
            // xval 是一个自定义变量，本质是模式匹配的绑定变量，就是吧Some(&xs[i])解构出来的值绑定给xval
            Some(xval) => println!("Index {}: {}", i, xval),
            None => println!("Index {}: Slow down! Out of bounds!", i),
        }
    }

    // 6. 胖指针 (Fat Pointer) 内存验证
    println!("\n--- 胖指针与内存分析 ---");
    println!("普通数组指针大小 (&[i32; 5]): {} bytes", mem::size_of::<&[i32; 5]>()); // 8 字节
    println!("切片胖指针大小 (&[i32]): {} bytes", mem::size_of::<&[i32]>());         // 16 字节 (指针 + len)

    /*
    普通指针（Thin Pointer）：如 &i32 或 &[i32; 5]（指向定长数组的引用），
    在内存中只包含一个地址（64 位系统上占 8 字节）。
    因为编译器在编译期就知道数组长度是 5，不需要额外记录。
    
    胖指针（Fat Pointer）：如切片引用 &[i32] 或动态单例 &dyn Trait。
    在内存中占 16 字节（2 个 usize）：前 8 字节：Data Pointer（指向底层的实际数据起始地址）。   
    后 8 字节：Length（记录当前切片包含多少个元素，即 usize 长度）。   
    */

    // ==================== 踩坑点对比说明 ====================
    //
    // 【踩坑点 1：编译期检测 (Compile-time Deny)】
    // 针对数组直接索引 `xs[5]`，编译器在常量折叠和 Lint 检查阶段发现定长数组必然溢出，
    // 会直接触发 `#[deny(unconditional_panic)]` 拒绝编译 (Compile Error)。
    // println!("{}", xs[5]);
    // Rust 编译器在编译期就能确定数组索引越界，因此会拒绝编译，防止运行时错误。

    // 【踩坑点 2：运行时崩溃 (Runtime Panic)】
    // 针对切片索引 `xs[..][5]`，`xs[..]` 将类型转成了动态长度的切片 `&[i32]`。
    // 类型系统无法在静态检查阶段100%保证其长度，因此可以通过编译，但会在运行时触发 Panic 崩溃。
    // println!("{}", xs[..][5]);
    // Rust 编译器无法在编译期确定切片的长度，因此允许编译，但在运行时会触发 panic，导致程序崩溃。
    // =========================================================
    // xs[..] 把数组强转成了切片类型 &[i32] 
    // 切片在类型系统里是动态长度的（它的长度是保存在运行时的胖指针里的）
    // 编译器在静态检查切片索引 slice[5] 时，类型系统只知道“这是一个切片”，
    // 不再把固定长度 5 硬编码在类型里，因此静态检查阶段无法 100% 确定它是否越界，
    // 选择放行通过编译，交由运行时（Runtime）在执行到该行时检查并抛出 Panic。   


    // xs[..] 表示借用整个数组作为切片，类型为 &[i32]，它的长度在运行时才确定。
    // [start..end] 表示从 start 到 end 的区间（左闭右开）。
    // [start..=end] 表示从 start 到 end 的区间（左闭右闭）。
    // [..] 表示整个数组/切片。
    // [start..] 表示从 start 到数组/切片末尾。
    // [..end] 表示从数组/切片开头到 end（不包含 end）。
    // [..=end] 表示从数组/切片开头到 end（包含 end）。
}