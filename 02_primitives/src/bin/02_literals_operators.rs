// ch02_primitives/src/bin/02_literals_operators.rs

fn main() {
    // 1. 整数与浮点加减法
    println!("1 + 2 = {}", 1u32 + 2); // 1u32 + 2 (自动推导 2 也是 u32)
    
    // 注意：如果是 1i32 - 2，结果是 -1i32
    println!("1 - 2 = {}", 1i32 - 2); 

    // 【踩坑点 1】：取消下行注释，尝试在 u32 下做无符号减法溢出
    // println!("1 - 2 = {}", 1u32 - 2);// 编译器报错: attempt to subtract with overflow
    // 【踩坑点 2】：取消下行注释，尝试在 u32 下做无符号加法溢出
    // println!("u32::MAX + 1 = {}", std::u32::MAX + 1); // 编译器报错: attempt to add with overflow
    // 无符号做减法 < 0 会报错，做加法 > u32::MAX 也会报错
    // 无符号整数范围是 [0, u32::MAX]，即 [0, 4294967295]，超出范围会 panic
 
    // 2. 科学计数法 (默认为 f64)
    println!("1e4 is {}, -2.5e-3 is {}", 1e4, -2.5e-3);

    // 3. 短路逻辑运算 (Short-circuiting)
    println!("true AND false is {}", true && false);
    println!("true OR false is {}", true || false);
    println!("NOT true is {}", !true);

    // 4. 按位运算与二进制格式化输出
    // {:04b} 表示格式化为 4 位宽度的二进制，高位补 0
    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 OR 0101 is  {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    
    // 位移操作
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2); // {:x} 十六进制输出

    // 5. 使用下划线提升数值可读性
    println!("One million is written as {}", 1_000_000u32);
}