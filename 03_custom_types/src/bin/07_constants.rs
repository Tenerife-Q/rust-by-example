//! 3.3 Constants (常量与静态变量)
//! 运行命令：cargo run -p ch03_custom_types --bin 07_constants
//! 静态分析：cargo clippy -p ch03_custom_types --bin 07_constants

#![allow(dead_code)]

// 全局变量声明在所有作用域之外
// 1. static 拥有全局唯一的物理内存地址，生命周期为整个程序运行期间 ('static)
static LANGUAGE: &str = "Rust";

// 2. const 属于编译期内联常量，无固定内存地址，编译时会在使用处直接替换为数值
const THRESHOLD: i32 = 10;

// 可变 static (展示用，实际开发中尽量避免使用)
static mut COUNTER: u32 = 0;

fn is_big(n: i32) -> bool {
    // 在函数内部访问常量 THRESHOLD
    n > THRESHOLD
}

fn main() {
    let n = 16;

    // 访问静态变量与常量
    println!("This is {}", LANGUAGE);
    println!("The threshold is {}", THRESHOLD);
    println!("{} is {}", n, if is_big(n) { "big" } else { "small" });

    // ==========================================
    // 💡 编译期与运行期的地址验证
    // ==========================================

    // static 变量拥有固定的内存地址，多次取地址结果相同
    let addr1 = &LANGUAGE as *const _;
    let addr2 = &LANGUAGE as *const _;
    println!("static LANGUAGE memory address: {:p}", addr1);
    assert_eq!(addr1, addr2);

    // ==========================================
    // 💡 踩坑与 unsafe 验证区间
    // ==========================================

    // //! TODO [踩坑练习 1]: 取消下一行的注释，观察尝试修改 const 变量时的报错：
    // // THRESHOLD = 5;

    // //! TODO [踩坑练习 2]: 取消下一行的注释，观察不指定类型时编译器的报错：
    // // const BAD_CONST = 100;

    // 访问或修改 static mut 变量必须放在 unsafe 块中
    unsafe {
        COUNTER += 1;
        println!("Mutable static COUNTER: {}", COUNTER);
    }
}