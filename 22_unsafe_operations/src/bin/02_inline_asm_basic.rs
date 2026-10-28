/*
// ==============================================================================
// 【核心机制精读总结：Inline Assembly - 基础与通用寄存器分配】
// 本模块揭示了如何使用 `asm!` 宏与硬件 CPU 直接对话。
// 核心机制在于 Rust 变量与 CPU 寄存器之间的“绑定契约”。
// ==============================================================================

use std::arch::asm;

// 为了保证内联汇编能正确编译，这里显式限制架构为 x86_64
#[cfg(target_arch = "x86_64")]
fn main() {
    // --------------------------------------------------------------------------
    // 1. Basic Usage: NOP 指令 (No Operation)
    // --------------------------------------------------------------------------
    unsafe {
        // 【流水线状态解密】：
        // `nop` 是一条什么都不做的指令，但在 CPU 架构底层，它通常占用一个完整的时钟周期。
        // 工业界应用：用于微秒级的精确时序控制（Timing Control），或者在动态代码热补丁（Hot Patching）
        // 中作为占位符使用，以便后续用 JMP 指令覆盖。
        asm!("nop");
    }

    // --------------------------------------------------------------------------
    // 2. Inputs and Outputs: 变量与寄存器的双向绑定
    // --------------------------------------------------------------------------
    let x: u64;
    unsafe {
        // 【LLVM 寄存器分配器（RegAlloc）解密】：
        // `out(reg) x` 告诉 LLVM：
        // "请帮我从通用寄存器池（General Purpose Registers，如 rax, rbx, rcx 等）中
        // 挑选一个处于空闲状态的寄存器。在执行完 `mov` 后，把这个寄存器里的值写回变量 x 的内存槽。"
        // 注意：我们在字符串模板中没有任何 `{}` 占位符。由于只有一个操作数，编译器会自动
        // 把它填入指令目标位置，但更严谨的做法是使用 `{0}`。
        asm!("mov {}, 5", out(reg) x);
    }
    assert_eq!(x, 5);
    println!("Output Register Test Passed: x = {}", x);

    let i: u64 = 3;
    let o: u64;
    unsafe {
        // 【指令流与格式化字符串机制】：
        // 这里模拟了两个变量的输入输出转换。
        // `in(reg) i` 将变量 `i` 的值加载到物理寄存器（记为 R_in）。
        // `out(reg) o` 分配一个目标寄存器（记为 R_out），并将最终结果写入 `o`。
        // {0} 对应 `o` (下标 0)， {1} 对应 `i` (下标 1)。
        asm!(
            "mov {0}, {1}",  // 指令1：将 R_in 寄存器的值复制到 R_out
            "add {0}, 5",    // 指令2：将 R_out 寄存器的值加 5
            out(reg) o,
            in(reg) i,
        );
    }
    assert_eq!(o, 8);
    println!("Multiple Instructions Test Passed: i = {}, o = {}", i, o);

    // --------------------------------------------------------------------------
    // 3. Inout: 读写复用寄存器优化
    // --------------------------------------------------------------------------
    let mut mut_x: u64 = 3;
    unsafe {
        // 【零成本抽象（Zero-cost Abstraction）与寄存器着色】：
        // 上面的例子使用了两个独立的物理寄存器（`i` 和 `o`）。
        // 但 x86 的 `add` 指令本来就是原地修改（in-place）的。
        // `inout(reg)` 强制 LLVM 对输入和输出分配【同一个物理寄存器】。
        // 这样不仅消除了 `mov` 数据搬运指令，还减轻了寄存器文件（Register File）的压力。
        asm!("add {0}, 5", inout(reg) mut_x);
    }
    assert_eq!(mut_x, 8);
    println!("Inout Mutating Test Passed: mut_x = {}", mut_x);

    let in_val: u64 = 3;
    let out_val: u64;
    unsafe {
        // 【别名映射 (Aliased Binding)】：
        // 即使是两个不同的 Rust 变量，我们也可以通过 `inout(reg) in_val => out_val`
        // 强迫 LLVM 在进入汇编前将 `in_val` 填入物理寄存器 Rx，
        // 汇编执行完毕后，将同一物理寄存器 Rx 的值提取给 `out_val`。
        // 这种语法提供了绝佳的局部变量隔离（无需把变量声明为 `mut`）。
        asm!("add {0}, 5", inout(reg) in_val => out_val);
    }
    assert_eq!(out_val, 8);
    println!("Inout Mapping Test Passed: out_val = {}", out_val);
}

#[cfg(not(target_arch = "x86_64"))]
fn main() {
    println!("This example requires x86_64 architecture to run.");
}
*/

// ==============================================================================
// 【核心机制精读总结：Inline Assembly - Mac M芯片 (AArch64) 专属】
// ==============================================================================

use std::arch::asm;

#[cfg(target_arch = "aarch64")]
fn main() {
    // --------------------------------------------------------------------------
    // 1. Basic Usage: NOP 指令 (No Operation)
    // --------------------------------------------------------------------------
    unsafe {
        // 【流水线状态解密】：占据流水线的一个指令周期，但不改变任何寄存器状态。
        asm!("nop");
    }

    // --------------------------------------------------------------------------
    // 2. Output: 让 CPU 物理寄存器向 Rust 变量输出数据
    // --------------------------------------------------------------------------
    let x: u64;
    unsafe {
        // 【AArch64 指令解析】：
        // `mov Xd, #imm` 是 ARM64 汇编，将立即数移入目标寄存器。
        // `#5` 在 ARM 汇编中表示立即数（Immediate value）5。
        // LLVM 会动态将 `{}` 替换为它分配的真实寄存器名（如 `x8`）。
        // 实际生成的汇编可能是：`mov x8, #5`
        asm!("mov {}, #5", out(reg) x);
    }
    assert_eq!(x, 5);
    println!("Output Test Passed: x = {}", x);

    // --------------------------------------------------------------------------
    // 3. Inputs and Outputs: 两个不同寄存器的数据流转
    // --------------------------------------------------------------------------
    let i: u64 = 3;
    let o: u64;
    unsafe {
        // 【占位符映射与指令集】：
        // {0} 绑定到 `out(reg) o` (目标物理寄存器 R_out)
        // {1} 绑定到 `in(reg) i` (源物理寄存器 R_in)
        // AArch64 的 add 语法：`add 目标寄存器, 源寄存器, #立即数`
        // 所以 `add {0}, {1}, #5` 翻译为硬件指令就是：R_out = R_in + 5
        asm!(
            "add {0}, {1}, #5",
            out(reg) o,
            in(reg) i,
        );
    }
    assert_eq!(o, 8);
    println!("Input/Output Test Passed: i = {}, o = {}", i, o);

    // --------------------------------------------------------------------------
    // 4. Inout: 读写复用同一个物理寄存器的极致优化
    // --------------------------------------------------------------------------
    let mut mut_x: u64 = 3;
    unsafe {
        // 【寄存器着色优化】：
        // `inout(reg)` 强迫 LLVM 让 {0} 在输入和输出阶段使用【同一个物理寄存器】。
        // 汇编指令：`add R_same, R_same, #5`
        // 直接在 CPU 内部完成原地累加，彻底消除了中间临时变量在内存中的拷贝。
        asm!("add {0}, {0}, #5", inout(reg) mut_x);
        // 等价于：
        // 1. 将 mut_x 的值加载到物理寄存器 R_same
        // 2. 执行 `add R_same, R_same, #5`
        // 3. 将 R_same 的值写回 mut_x 的内存地址
    }
    assert_eq!(mut_x, 8);
    println!("Inout Mutating Test Passed: mut_x = {}", mut_x);

    // --------------------------------------------------------------------------
    // 5. Inout Alias: 两个变量映射到同一个物理寄存器
    // --------------------------------------------------------------------------
    let in_val: u64 = 3;
    let out_val: u64;
    unsafe {
        // 【内存屏障与别名映射】：
        // 虽然在 Rust 层面 `in_val` 和 `out_val` 是不同的内存地址，
        // 但 `in_val => out_val` 强迫它们在进入和离开 CPU 流水线时，穿过同一个硬件寄存器。
        asm!("add {0}, {0}, #5", inout(reg) in_val => out_val);
        // 等价于：
        // 1. 将 `in_val` 的值加载到物理寄存器 R_alias
        // 2. 执行 `add R_alias, R_alias, #5` => R_alias = R_alias + 5
        // 3. 将 R_alias 的值写回 `out_val` 的内存地址
    }
    assert_eq!(out_val, 8);
    println!("Inout Mapping Test Passed: out_val = {}", out_val);
}

#[cfg(not(target_arch = "aarch64"))]
fn main() {
    println!("This version of the code is strictly written for AArch64 (Apple Silicon).");
}