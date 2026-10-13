// src/bin/12_methods.rs

// 定义一个包含 i32 的结构体
struct Owner(i32);

impl Owner {
    // 显式为不可变借用 &self 标注生命周期参数 'a
    fn print<'a>(&'a self) {
        println!("`print`: Owner value is {}", self.0);
    }

    // 显式为可变借用 &mut self 标注生命周期参数，并修改内部数据
    fn add_one<'a>(&'a mut self) {
        self.0 += 1; // self.0 的生命周期与 self 相同，因此可以安全地修改
        // self.0中self表示当前结构体实例的引用，.0表示访问结构体的第一个字段（在这里是i32类型的值）。
        // self.0 等价于（*self).0，表示解引用 self 并访问其第一个字段。
        // .运算符可以自动解引用
    }
}

fn main() {
    let mut owner = Owner(18);

    // 调用可变方法，内部借用并修改数据
    owner.add_one();

    // 调用不可变方法打印数据
    owner.print();

    println!("Methods lifetime analysis completed successfully.");
}