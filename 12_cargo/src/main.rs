// 12_cargo/src/main.rs

// 在 Rust 2018/2021 Edition 中，只要 Cargo.toml 的 [dependencies] 中配置了 clap，
// 就可以直接在代码中使用 `use clap::...`，无需书写 `extern crate clap;`。
use clap::{App, Arg};

// 引入 build.rs 在 OUT_DIR 目录下生成的动态 Rust 代码
include!(concat!(env!("OUT_DIR"), "/hello.rs"));

fn main() {
    println!("=== 12.1 Dependencies & 12.4 Build Scripts 演示 ===");

    // 1. 读取 build.rs 注入的编译期环境变量
    let build_var = env!("CUSTOM_BUILD_VAR");
    println!("获取到 build.rs 注入的环境变量: {}", build_var);

    // 2. 调用 build.rs 动态生成的函数
    println!("调用 build.rs 生成的函数: {}", message_from_build_script());

    // 3. CLI 参数解析演示
    let matches = App::new("ch12_cargo")
        .version("0.1.0")
        .about("Cargo 深度精读演示程序")
        .arg(
            Arg::with_name("CONFIG")
                .help("指定配置文件路径")
                .required(false)
                .index(1),
        )
        .get_matches();

    if let Some(config_path) = matches.value_of("CONFIG") {
        println!("获取到传入的配置文件路径: {}", config_path);
    } else {
        println!("未传入配置文件路径，使用默认模式运行。");
    }
}