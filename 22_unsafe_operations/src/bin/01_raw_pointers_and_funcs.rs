// ==============================================================================
// 【核心机制精读总结：Raw Pointers & Unsafe Functions】
// ==============================================================================

use std::slice;

fn main() {
    // --------------------------------------------------------------------------
    // 1. Raw Pointers (裸指针的生成与解引用)
    // --------------------------------------------------------------------------
    
    // 【底层类型与出处（Provenance）降级】：
    // `&10` 会将 `10` 存储在局部栈帧上（或静态数据段），并生成一个 `&i32` 类型的共享引用。
    // `as *const u32` 触发了类型转换（Pointer Cast）。
    // 在 LLVM 层面，引用和裸指针都是机器字（如 64-bit 指针）。
    // 这一步仅仅是丢弃了高层语义（生命周期 'a），是一个【安全】的纯标量操作。
    let raw_p: *const u32 = &10;

    // `unsafe` 块是词法作用域上的豁免权声明。编译器将允许生成内存访问指令。
    unsafe {
        // 【内存访问解密】：
        // 这里的 `*raw_p` 对应 LLVM IR 中的 `load i32, i32* %raw_p`。
        // 如果 `raw_p` 未对齐（非 4 的倍数）或指向未映射的内存（如 Null），
        // 硬件 MMU 会触发缺页中断，内核将发送 SIGSEGV 信号导致崩溃。
        // 由于我们在契约上保证了 `&10` 的栈地址有效，这里的读取是安全的。
        assert!(*raw_p == 10);
    }

    // --------------------------------------------------------------------------
    // 2. Calling Unsafe Functions (调用不安全函数与胖指针重构)
    // --------------------------------------------------------------------------
    let some_vector = vec![1, 2, 3, 4];

    // 【内存布局探究】：
    // `some_vector` 在栈上的布局为 24 字节（64位机器）：
    // [ ptr (8 bytes) | capacity (8 bytes) | length (8 bytes) ]
    // `as_ptr()` 提取出 `ptr`，返回 `*const u32` 类型的瘦指针（Thin Pointer）。
    let pointer = some_vector.as_ptr();
    
    // 提取长度，值为 4。
    let length = some_vector.len();

    unsafe {
        // 【胖指针的 ABI 构造】：
        // `slice::from_raw_parts` 是一个 `unsafe fn`。
        // 在底层，它将 `pointer` 和 `length` 打包成一个 16 字节的复合结构（胖指针）：
        // struct SliceDescriptor { data: *const u32, len: usize }
        // 
        // 【极致 UB 防线（必须严格遵守的先决条件）】：
        // 1. `pointer` 必须是非空的、且针对 `u32` 必须是 4 字节对齐的（Aligned）。
        // 2. 内存区域 `[pointer, pointer + length * 4)` 必须是在当前生命周期内合法分配的（Allocated）。
        // 3. 构造出的切片 `my_slice` 在其生命周期内，其底层内存绝不允许被其他任何指针写入（遵守 Stacked Borrows 别名规则），否则会破坏编译器的死代码消除和寄存器缓存假设。
        // 4. 总字节大小不能超过 `isize::MAX`（因为底层指针计算基于 ptrdiff_t）。
        let my_slice: &[u32] = slice::from_raw_parts(pointer, length);
        // &[u32] 是一个胖指针类型，包含了数据指针和长度信息。它的内存布局与 `Vec` 的切片视图是一致的。
        // 前面要有&是因为 slice::from_raw_parts 返回的是一个引用类型，表示对原始数据的借用。
        // my_slice本质上是一个胖指针结构体，包含了数据指针和长度信息。它的内存布局与 Vec 的切片视图是一致的。
        // 字面类型是切片引用，将动态大小转换成固定大小的引用，满足编译器的类型系统要求。

        // 验证重构的胖指针所代理的内存视图，与 `Vec` 的切片视图是一致的。
        assert_eq!(some_vector.as_slice(), my_slice);
        
        println!("Raw pointer deref successful, value: {}", *raw_p);
        println!("Reconstructed slice from raw pointer: {:?}", my_slice);
    }
}