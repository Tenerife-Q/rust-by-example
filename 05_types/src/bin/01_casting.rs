// 针对整型溢出字面量的 Lint 控制：
// 允许显式在字面量转换中写出会溢出的代码以作演示
#![allow(overflowing_literals)]

fn main() {
    // =========================================================================
    // 1. 绝无隐式转换 (No Implicit Coercion)
    // =========================================================================
    let decimal = 65.4321_f32;

    // 【故意触发报错体验 1】：取消下一行的注释，观察编译报错
    // let integer: u8 = decimal; 
    // 编译器报错信息: expected `u8`, found `f32` (Rust 不会自动帮做隐式截断)

    // 正确做法：显式使用 `as` 转换
    let integer = decimal as u8; // 65.4321 -> 65
    let character = integer as char; // ASCII 65 -> 'A'

    // 【故意触发报错体验 2】：取消下一行的注释，观察非法转换
    // let character_invalid = decimal as char;
    // 编译器报错信息: cannot cast `f32` as `char` (Float 不能直接转为 char)

    println!("Casting: {} -> {} -> {}", decimal, integer, character);

    // =========================================================================
    // 2. 整型截断与模运算 (Integer Truncation & Bitwise Behavior)
    // =========================================================================
    // 1000 的二进制表示: 0000_0011_1110_1000 (16位)
    println!("1000 as u16 is: {}", 1000 as u16); // 完全容纳，保持 1000

    // 转换为 u8 时，仅保留低 8 位 (LSB): 1110_1000 -> 十进制 232
    // 高8位的 0000_0011 被截断丢弃
    // 底层数学原理: 1000 % 256 = 232
    println!("1000 as u8 is: {}", 1000 as u8);
    println!("1000 mod 256 is: {}", 1000 % 256);

    // 负数转无符号：-1 在 i8 补码中为 1111_1111，重新解释为 u8 即 255
    println!("  -1 as a u8 is: {}", (-1_i8) as u8);

    // 有符号与无符号位重解释 (Bit Reinterpretation)
    // 232 的二进制为 1110_1000。作为 i8 解析时，最高位为 1，补码对应 -24
    println!(" 232 as an i8 is: {}", 232 as i8);

    // =========================================================================
    // 3. 浮点数转整数：饱和转换 (Saturating Cast)
    // =========================================================================
    // 自 Rust 1.45 起，float as int 默认带有边界饱和保护（避免 UB 未定义行为）
    println!(" 300.0 as u8 is: {}", 300.0_f32 as u8); // 超过 u8::MAX (255) -> 饱和为 255
    println!("-100.0 as u8 is: {}", -100.0_f32 as u8); // 低于 u8::MIN (0)   -> 饱和为 0
    println!("   nan as u8 is: {}", f32::NAN as u8); // NaN 不是有效数字    -> 结果为 0

    // =========================================================================
    // 4. 极致性能：Unsafe Unchecked Cast (跳过边界检查)
    // =========================================================================
    // 如果确定数值在安全范围内，且追求绝对零开销，可以调用 unsafe 函数
    unsafe {
        // 注意：超出范围时会直接发生底层位截断/溢出，不进行饱和限制
        println!("300.0 as u8 (unchecked) is: {}", 300.0_f32.to_int_unchecked::<u8>()); // 截断结果: 44
        println!("-100.0 as u8 (unchecked) is: {}", (-100.0_f32).to_int_unchecked::<u8>()); // 截断结果: 156
        println!("nan as u8 (unchecked) is: {}", f32::NAN.to_int_unchecked::<u8>()); // 未定义/未指定值: 0
    }


    // 1. 验证 bool -> integer (允许)
    let flag = true;
    println!("true as i32: {}", flag as i32); // 输出 1

    // 2. 尝试 integer -> bool (解除下行注释观察编译器报错)
    // let is_true = 1_i32 as bool; 

    // 3. 验证 u8 -> char (允许) 与 u32 -> char (不允许)
    let code: u8 = 66;
    println!("66 as char: {}", code as char); // 输出 'B'

    // let big_code: u32 = 66;
    // let ch = big_code as char; // ❌ 编译报错：cannot cast `u32` as `char` (需使用 char::from_u32)
}