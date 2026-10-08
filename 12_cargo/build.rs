// 12_cargo/build.rs
// 注意：该文件放置在 12_cargo/ 目录下，与 Cargo.toml 平级

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("=== 正在执行 12.4 build.rs 预编译脚本 ===");

    // 1. 获取 Cargo 提供的编译输出目录环境变量 (OUT_DIR)
    // OUT_DIR 是 target/debug/build/ch12_cargo-<hash>/out/ 路径
    let out_dir = env::var_os("OUT_DIR").expect("未能获取 OUT_DIR 环境变量");
    let dest_path = Path::new(&out_dir).join("hello.rs");

    // 2. 模拟代码生成 (Code Generation)：在编译期向 OUT_DIR 写入自动生成的 Rust 代码
    let generated_code = r#"
        pub fn message_from_build_script() -> &'static str {
            "Hello from dynamically generated code by build.rs!"
        }
    "#;
    fs::write(&dest_path, generated_code).expect("无法写入生成的代码文件");

    // 3. 向编译期注入环境变量 (可在代码中使用 env!("CUSTOM_BUILD_VAR") 访问)
    println!("cargo:rustc-env=CUSTOM_BUILD_VAR=Powered_By_Rust_Build_Script");

    // 4. 增量构建优化：告诉 Cargo 只有当 build.rs 文件改变时才重新触发执行 build.rs
    println!("cargo:rerun-if-changed=build.rs");
}