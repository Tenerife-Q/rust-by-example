// ==============================================================================
// 【核心机制精读总结：Inline Assembly - ABI Clobber 与 优化屏障】
// ==============================================================================

use std::arch::asm;

// 定义一个标准的外部 C ABI 兼容函数
extern "C" fn multiply_by_two(arg: i32) -> i32 {
    println!(">>> [C ABI Call] Triggered from inside Assembly! arg = {}", arg);
    arg * 2
}

#[cfg(target_arch = "aarch64")]
fn main() {
    // --------------------------------------------------------------------------
    // 1. Symbol operands and ABI clobbers (跨越 ABI 边界的汇编调用)
    // --------------------------------------------------------------------------
    let arg: i32 = 42;
    let result: i32;

    /*
    unsafe {
        // 【调用约定解密】：
        // 在 AArch64 中，C ABI 要求第 1 个参数放在 w0/x0，返回值放在 w0/x0。
        // 我们利用 `blr` (Branch with Link to Register) 指令跳转并保存返回地址到 lr。
        asm!(
            "blr {fn_ptr}",          // 跳转执行外部函数
            fn_ptr = in(reg) multiply_by_two, // 将函数地址强行加载入某个通用寄存器
            in("w0") arg,            // 严格遵循 ABI：参数必须放在 w0
            out("w0") result,        // 严格遵循 ABI：返回值从 w0 捞出
            // 【保命符】：通知编译器 x0-x17, lr 等所有 Caller-saved 寄存器已被摧毁！
            clobber_abi("C"),
        );
    }
    */
    unsafe {
        // 【调用约定解密 (修正版)】：
        // 使用 `inout("w0") arg => result` 是处理 ABI 同位寄存器（in/out 都在 w0）的最佳实践。
        // 它向 LLVM 下达了精确的流水线时序指令：
        // 1. 进入汇编前，把 `arg` 放入 w0。
        // 2. 执行汇编 (`blr` 跳转，外部 C 函数会读取 w0，执行计算，并把结果写回 w0)。
        // 3. 离开汇编后，直接从 w0 提取数据赋给 `result`。
        asm!(
            "blr {fn_ptr}",
            fn_ptr = in(reg) multiply_by_two,
            inout("w0") arg => result, // 【完美修复】：强迫同一个寄存器在输入输出生命周期串联
            clobber_abi("C"),
        );
    }
    assert_eq!(result, 84);
    println!("ABI Clobber Test Passed: result = {}", result);

    // --------------------------------------------------------------------------
    // 2. Labels (安全隔离的 GNU 局部控制流)
    // --------------------------------------------------------------------------
    let mut counter: u64 = 5;
    unsafe {
        // 【控制流/流水线预测解密】：
        // 这里手动用汇编编写了一个原子级的紧凑循环（Tight Loop）。
        // 只能使用数字标号（如 `1:`），防止在 LTO（链接期优化）或 Inline 时发生符号碰撞。
        asm!(
            "1:",                      // 定义局部标签 1
            "subs {0}, {0}, #1",       // AArch64 `subs`：减 1，并更新硬件状态标志位 (Flags)
            "b.ne 1b",                 // Branch Not Equal: 如果结果不为 0，向后(backward)跳跃到标签 1
            inout(reg) counter,
        );
    }
    assert_eq!(counter, 0);
    println!("Local Labels Loop Test Passed: counter = {}", counter);

    // --------------------------------------------------------------------------
    // 3. Options (深度介入 LLVM 编译管线的优化决策)
    // --------------------------------------------------------------------------
    let a: u64 = 10;
    let b: u64 = 20;
    let c: u64;
    unsafe {
        // 【编译器约束解密】：
        // 加法运算非常纯粹。我们赋予 LLVM 最大的自由度：
        // 1. pure：如果发现 `c` 后续没被使用，LLVM 会直接删除这几行汇编。
        // 2. nomem：告诉别名分析器（Alias Analysis），这里没有内存突变（Mutation）。
        // 3. nostack：告诉代码生成器（CodeGen），无需触碰栈指针（SP）。
        asm!(
            "add {0}, {1}, {2}",
            out(reg) c,
            in(reg) a,
            in(reg) b,
            options(pure, nomem, nostack),
        );
    }
    assert_eq!(c, 30);
    println!("Optimized Options Test Passed: 10 + 20 = {}", c);
}

#[cfg(not(target_arch = "aarch64"))]
fn main() {
    println!("This version of the code is strictly written for AArch64 (Apple Silicon).");
}