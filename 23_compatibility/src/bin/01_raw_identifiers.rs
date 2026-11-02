// ==============================================================================
// 【核心机制精读总结：Raw Identifiers (原始标识符)】
// 本模块展示词法分析器（Lexer）层面的关键字转义逃逸机制。
// 语法：`r#keyword`
// ==============================================================================

// ------------------------------------------------------------------------------
// 1. 模拟一个跨 Edition 或 FFI 暴露的底层 C 兼容结构体与函数
// ------------------------------------------------------------------------------
mod legacy_ffi_or_2015_crate {
    // 结构体字段名与 Rust 严格保留关键字冲突：`type`, `match`
    pub struct ProtocolFrame {
        pub r#type: u16,   // `type` 是 Rust 类型别名关键字
        pub r#match: bool, // `match` 是 Rust 模式匹配关键字
    }

    // 函数名与 Rust 2018 引入的关键字 `try` 冲突
    // 符号在被编译器解析后，符号表（Symbol Table）中注册的纯函数名仍是 "try"
    pub fn r#try() -> &'static str {
        "Executed legacy symbol [try] successfully"
    }
}

fn main() {
    // 【词法分析器脱糖解密】：
    // 编译器看到 `legacy_ffi_or_2015_crate::r#try()` 时：
    // Lexer 剥离 `r#`，生成普通 `Ident("try")`，从而通过 AST 语法树函数调用校验。
    let result = legacy_ffi_or_2015_crate::r#try();
    println!("Function invoke: {}", result);

    // 【内存访问与字段投射】：
    // 在 LLVM IR 层面，结构体字段按偏移量计算（GEP 指令）。
    // `r#type` 与 `r#match` 仅仅是前端词法层面的逃逸标签，底层内存布局完全不受影响。
    let frame = legacy_ffi_or_2015_crate::ProtocolFrame {
        r#type: 0x0800, // IPv4 协议号
        r#match: true,
    };

    println!(
        "Struct field extraction: type = {:#06x}, match = {}",
        frame.r#type, frame.r#match
    );
}