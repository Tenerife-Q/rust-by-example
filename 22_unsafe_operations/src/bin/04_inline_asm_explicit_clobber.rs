// ==============================================================================
// 【核心机制精读总结：Inline Assembly - 显式寄存器与 Clobber 破坏防范】
// 本模块针对 AArch64 架构，演示如何强行夺取特定物理寄存器的控制权，
// 并通过 Clobber 列表维护 LLVM 寄存器分配器的状态机不变量。
// ==============================================================================

use std::arch::asm;

#[cfg(target_arch = "aarch64")]
fn main() {
    // --------------------------------------------------------------------------
    // 1. Explicit register operands (显式寄存器操作数)
    // --------------------------------------------------------------------------
    // 假设我们在模拟某种严格的调用约定（Calling Convention）或底层接口，
    // 强制要求操作数必须放在 x0 和 x1 中。
    let operand_a: u64 = 10;
    let operand_b: u64 = 20;
    let result: u64;

    unsafe {
        // 【底层指令解密】：
        // 注意：在汇编指令字符串中，我们【没有】为 x0 和 x1 使用 `{}` 占位符！
        // 而是直接硬编码了硬件寄存器名称 `x0` 和 `x1`。
        // `in("x0")` 是一条绝对命令，强迫 LLVM 跨越分配算法，直接把 `operand_a` 加载入 x0。
        asm!(
            "mul {0}, x0, x1", // AArch64 mul 指令：目标寄存器 = x0 * x1
            out(reg) result,   // 结果存放处，随便 LLVM 给分配哪个寄存器（使用 {0} 代表）
            in("x0") operand_a,
            in("x1") operand_b,
        );
    }
    assert_eq!(result, 200);
    println!("Explicit Register Test Passed: 10 * 20 = {}", result);

    // --------------------------------------------------------------------------
    // 2. Clobbered registers (寄存器破坏声明：保护 LLVM 现场)
    // --------------------------------------------------------------------------
    let input_val: u64 = 5;
    let final_result: u64;

    unsafe {
        // 【现场保护解密】：
        // 在这段汇编中，我们偷偷把物理寄存器 `x7` 当作了一个“临时暂存器（Scratchpad）”，
        // 把 100 塞进去了，然后参与计算。
        // 对于 LLVM 的控制流图（CFG）而言，`x7` 在这里发生了“暗中变异”。
        // 如果我们不加最后一行的 `out("x7") _`，这段代码在 Release 模式下极大概率会崩溃，
        // 因为 LLVM 可能正用 `x7` 存着其他关键数据（如函数返回地址或栈帧指针）。
        asm!(
            "mov x7, #100",         // 私自修改 x7，注入立即数 100
            "add {0}, {1}, x7",     // 目标 = input_val + x7
            out(reg) final_result,  // 绑定 {0}
            in(reg) input_val,      // 绑定 {1}
            
            // 【核心防御】：通知编译器 x7 已被污染！
            // LLVM 会在此处构建一个“活跃度屏障（Liveness Barrier）”，
            // 确保在执行 asm! 之前，没有任何有用的 Rust 变量残留在 x7 中。
            out("x7") _, 
            // 这行告诉 LLVM：x7 已经被破坏，任何之前存放在 x7 的值都不再有效。
            // 下划线 `_` 表示我们不关心 x7 的最终值，只要它被标记为 clobbered 即可。
        );
    }
    assert_eq!(final_result, 105);
    println!("Clobbered Register Test Passed: 5 + 100 = {}", final_result);
}

#[cfg(not(target_arch = "aarch64"))]
fn main() {
    println!("This version of the code is strictly written for AArch64 (Apple Silicon).");
}