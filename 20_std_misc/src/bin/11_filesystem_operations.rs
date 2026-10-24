// ==============================================================================
// 【核心机制精读总结】
// 1. 初学者痛点：跨平台的文件操作（尤其是软链接） API 完全不同，很难写出兼容代码。
// 2. 官方设计：`std::fs` 统一了常规的文件和目录操作。而针对底层差异极大的功能（如软链接），
//    Rust 通过强大的 `#[cfg(target_family = "...")]` 属性宏（条件编译），在编译期将不属于
//    目标操作系统的代码直接剥离，实现真正的“零成本跨平台”。
// 3. 错误捕获闭包：大量使用了 `.unwrap_or_else(|why| { ... })`。这是一种惰性求值策略，
//    只有在 Err 发生时，闭包里的逻辑才会被执行并获取到具体的操作系统错误码。
// ==============================================================================

use std::fs;
use std::fs::{File, OpenOptions};
use std::io;
use std::io::prelude::*;
use std::path::Path;

// 导入针对不同操作系统的特定扩展 API
#[cfg(target_family = "unix")]
use std::os::unix;
#[cfg(target_family = "windows")]
use std::os::windows;

// 【`?` 操作符脱糖机制】：
// 实现一个类似 Linux `cat` 的功能。
// 这里的 `?` 是极其强大的语法糖！它相当于：
// match File::open(path) {
//     Ok(f) => f,
//     Err(e) => return Err(e.into()), // 自动类型转换并提前返回
// }
// 它让错误像气泡一样一层层冒出，极大减少了嵌套。
fn cat(path: &Path) -> io::Result<String> {
    let mut f = File::open(path)?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

// 实现 `% echo s > path` 覆盖写入
fn echo(s: &str, path: &Path) -> io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(s.as_bytes())
}

// 实现 `% touch path`，如果文件不存在就创建，存在就忽略
fn touch(path: &Path) -> io::Result<()> {
    // OpenOptions 提供了比 File::create 更细粒度的文件标志位控制
    // 
    match OpenOptions::new().create(true).write(true).open(path) {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

fn main() {
    println!("`mkdir a`");
    // 创建目录。如果已存在，会返回 AlreadyExists 类型的 Err
    match fs::create_dir("a") {
        Err(why) => println!("! {:?}", why.kind()),
        Ok(_) => {},
    }

    println!("`echo hello > a/b.txt`");
    echo("hello", &Path::new("a/b.txt")).unwrap_or_else(|why| {
        println!("! {:?}", why.kind());
    });

    println!("`mkdir -p a/c/d`");
    // 递归创建多级目录（类似 mkdir -p）
    fs::create_dir_all("a/c/d").unwrap_or_else(|why| {
        println!("! {:?}", why.kind());
    });

    println!("`touch a/c/e.txt`");
    touch(&Path::new("a/c/e.txt")).unwrap_or_else(|why| {
        println!("! {:?}", why.kind());
    });

    println!("`ln -s ../b.txt a/c/b.txt`");
    // 【编译期黑魔法：条件编译】：
    // Rust 编译器会在编译时检查当前操作系统。如果是 Mac/Linux，只有上半部分代码会被编译进二进制文件；
    // 如果是 Windows，只有下半部分会被编译。跨平台不再需要运行时 if-else 牺牲性能！
    #[cfg(target_family = "unix")] {
        unix::fs::symlink("../b.txt", "a/c/b.txt").unwrap_or_else(|why| {
            println!("! {:?}", why.kind());
        });
    }

    #[cfg(target_family = "windows")] {
        windows::fs::symlink_file("../b.txt", "a/c/b.txt").unwrap_or_else(|why| {
            println!("! {:?}", why.to_string());
        });
    }

    println!("`cat a/c/b.txt`");
    match cat(&Path::new("a/c/b.txt")) {
        Err(why) => println!("! {:?}", why.kind()),
        Ok(s) => println!("> {}", s),
    }

    println!("`ls a`");
    // 【读取目录内容】：`read_dir` 返回一个迭代器，它产出的是 Result<DirEntry>
    // 因为即使成功打开了目录，在遍历过程中，某些文件可能由于权限原因无法被读取。
    match fs::read_dir("a") {
        Err(why) => println!("! {:?}", why.kind()),
        Ok(paths) => for path in paths {
            println!("> {:?}", path.unwrap().path());
        },
    }

    println!("`rm a/c/e.txt`");
    // 删除文件
    fs::remove_file("a/c/e.txt").unwrap_or_else(|why| {
        println!("! {:?}", why.kind());
    });

    println!("`rmdir a/c/d`");
    // 删除空目录（如果目录非空会报错，若要强制删除可用 remove_dir_all）
    fs::remove_dir("a/c/d").unwrap_or_else(|why| {
        println!("! {:?}", why.kind());
    });
}