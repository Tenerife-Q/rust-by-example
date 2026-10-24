// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：跨语言调用时，内存布局完全不同。如果把 Rust 的结构体直接丢给 C 语言函数，
//    C 语言读到的可能是一堆乱码（因为 Rust 编译器默认会随机对齐和重排字段以优化内存）。
// 2. 官方设计：通过 `#[repr(C)]` 强制 Rust 编译器采用 C 语言标准的 ABI（应用二进制接口）内存布局；
//    通过 `extern` 块声明外部 C 函数签名。
// 3. 底层慢动作（unsafe 的契约）：因为编译器无法穿透到已编译的 C 语言二进制动态库中去检查
//    内存是否溢出、生命周期是否越界，所以**所有的 FFI 调用天生都是 `unsafe` 的**。
//    开发者需要使用 `unsafe { ... }` 块，向编译器发誓：“我已人工验证过这段 C 代码不会破坏内存安全，请放行！”
// 4. 工业界怎么用：通常会建立一个以 `-sys` 结尾的底层 FFI crate（纯 unsafe 绑定），
//    然后再在此之上包装一层“Safe Rust API”，让业务侧开发者完全感受不到 C 语言的存在。
// ==============================================================================

use std::fmt;

// 【外部符号链接黑魔法】：
// `#[link(name = "m")]` 实际上是告诉底层的链接器（Linker，比如 ld 或 lld）：
// “在最后将目标文件打包成可执行文件时，请帮我链接系统的 `libm.so` (Unix) 或 `msvcrt.dll` (Windows)。”
#[cfg(target_family = "windows")]
#[link(name = "msvcrt")]
extern "C" { // 注意：现代 Rust 推荐明确写出 "C" ABI，虽然原书省略了 "C"
    // 声明 C 语言中的单精度复数开平方函数
    fn csqrtf(z: Complex) -> Complex;
    fn ccosf(z: Complex) -> Complex;
}

#[cfg(target_family = "unix")]
#[link(name = "m")]
extern "C" {
    fn csqrtf(z: Complex) -> Complex;// csqrtf 是 C 语言标准库中单精度复数开平方函数的名字。它的签名是 `Complex -> Complex`，
    fn ccosf(z: Complex) -> Complex;// ccosf 是 C 语言标准库中单精度复数余弦函数的名字。它的签名是 `Complex -> Complex`，
}

// // Since calling foreign functions is considered unsafe,
// // it's common to write safe wrappers around them.
// 【工业界级封装模式】：
// 虽然底层的 `ccosf` 是不安全的，但由于数学函数通常是“纯函数”（不涉及指针读写和并发竞争），
// 我们可以提供一个对外公开的、完全 safe 的包装函数！
// 调用这个函数的 Rust 用户根本不需要写 unsafe。
fn cos(z: Complex) -> Complex {
    unsafe { ccosf(z) }
}

fn main() {
    // z = -1 + 0i
    let z = Complex { re: -1., im: 0. };

    // // calling a foreign function is an unsafe operation
    // 如果直接调用裸的外部函数，必须包裹在 unsafe 块中，否则编译器会无情报错。
    let z_sqrt = unsafe { csqrtf(z) };

    println!("the square root of {:?} is {:?}", z, z_sqrt);

    // // calling safe API wrapped around unsafe operation
    // 调用安全包装后的 API，就像调用原生 Rust 代码一样轻松。
    println!("cos({:?}) = {:?}", z, cos(z));
}

// // Minimal implementation of single precision complex numbers
// 【核心内存布局契约 - repr(C)】：
// 如果没有 `#[repr(C)]`，Rust 可能会为了对齐优化，把 im 放在 re 前面，或者插入奇怪的 padding。
// 加了之后，它在内存中就绝对等价于 C 语言的 `struct { float re; float im; };`。
// 这是 C/Rust 能够互相通信的物理基础！
#[repr(C)]
#[derive(Clone, Copy)]
struct Complex {
    re: f32,
    im: f32,
}

// 仅仅是为了让打印结果好看一点，实现 Debug trait
impl fmt::Debug for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.im < 0. {
            write!(f, "{}-{}i", self.re, -self.im)
        } else {
            write!(f, "{}+{}i", self.re, self.im)
        }
    }
}