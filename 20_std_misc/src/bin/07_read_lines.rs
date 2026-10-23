// ==============================================================================
// 【核心机制精读总结】
// 1. 官方设计初衷：为了避免将巨型文件一次性载入内存，Rust 提供了基于缓冲区（Buffer）的读取方式。
// 2. 底层流转（BufReader）：`BufReader` 内部默认维护了一个 8KB 的堆内存缓冲。
//    当你尝试读一行时，它会一次性从磁盘拉取最多 8KB 数据到缓冲中，然后在内存里按换行符（\n）切割。
//    读完这 8KB 后，再去磁盘拉下一次。极大减少了昂贵的 IO 系统调用次数，且内存占用永远极小！
// 3. 泛型约束解密：`P: AsRef<Path>` 是一种“鸭子类型”的极致优雅体现。
//    由于标准库为 `String`、`&str` 和 `PathBuf` 都实现了转成 `Path` 引用的 trait，
//    所以该函数可以无缝接受这三种不同类型的输入参数，调用方体验拉满！
// ==============================================================================

use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // 这是一个我们预先准备好的假想 hosts 文件路径
    let filename = "./hosts.txt";

    // 尝试获取一个包裹着文件行的“迭代器”
    if let Ok(lines) = read_lines(filename) {
        // 【迭代器消耗机制】：
        // 1. `lines` 此时是一个实现了 `Iterator` 的对象，里面不包含整个文件的内容！
        // 2. `map_while(Result::ok)` 是一层极为优雅的函数式操作：
        //    它会不断调用 `.next()`。因为读取磁盘可能会半路失败（比如网络盘断开），
        //    每一次 `.next()` 都是 `Result<String>`。
        //    `Result::ok` 会把 `Ok(String)` 转成 `Some(String)` 继续处理，把 `Err` 转成 `None` 从而优雅终止循环。
        for line in lines.map_while(Result::ok) {
            println!("{}", line);
        }
    }
}

// 【硬核函数签名拆解】：
// 1. `<P>`: 定义了一个泛型类型 P。
// 2. `where P: AsRef<Path>`: 泛型约束，P 必须是可以借用为 `Path` 类型的某样东西（比如 &str）。
// 3. `-> io::Result<...>`: 第一层外壳，如果连文件都打不开，立刻返回 Err。
// 4. `io::Lines<...>`: 标准库内置的迭代器结构体，专门负责在遇到换行符时切断并吐出一个个 `String`。
// 5. `io::BufReader<File>`: 核心底层组件，拥有 `File` 的所有权，内部带有一个动态数组做缓冲池。
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    // 利用传入的泛型参数打开文件。如果找不到文件，`?` 提前抛出错误。
    let file = File::open(filename)?;
    
    // 【所有权转移与结构包装】：
    // `File::open` 返回的 `file` （具有独占所有权）被作为参数传递给了 `BufReader::new()`。
    // 这意味着 `BufReader` 吞噬了 `file`，从此由 `BufReader` 全权负责在 Drop 时关闭底层文件！
    // 最后调用 `.lines()`，把 BufReader 再次消费，转化成了一个按行解析的迭代器。
    Ok(io::BufReader::new(file).lines())
}