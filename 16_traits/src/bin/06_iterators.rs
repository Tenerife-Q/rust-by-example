// src/bin/06_iterators.rs

// 定义一个用于生成斐波那契数列的结构体
struct Fibonacci {
    curr: u32,
    next: u32,
}

// 为 `Fibonacci` 实现 `Iterator` 特征。
// `Iterator` 特征只要求定义 `next` 方法，并使用关联类型声明返回项的类型。
impl Iterator for Fibonacci {
    // 我们可以使用 Self::Item 在后续代码中引用这个类型
    type Item = u32; // 类似于其他语言的 `typedef` 或 `type alias`，这里声明了迭代器的返回类型为 u32。

    // 这里使用 `curr` 和 `next` 定义序列的演进逻辑。
    // 返回类型是 `Option<T>`：
    // - 当迭代完成时返回 `None`。
    // - 否则，下一个值被包裹在 `Some` 中返回。
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.curr;
        self.curr = self.next;
        self.next = current + self.next;

        // 由于斐波那契序列没有终点，迭代器将永远不会返回 `None`，总是返回 `Some`。
        Some(current)
    }
}

// 返回一个斐波那契序列生成器
fn fibonacci() -> Fibonacci {
    Fibonacci { curr: 0, next: 1 }
}

fn main() {
    // `0..3` 是一个生成 0、1、2 的迭代器。
    let mut sequence = 0..3;

    println!("Four consecutive 'next' calls on 0..3");
    println!("> {:?}", sequence.next()); // Some(0)
    println!("> {:?}", sequence.next()); // Some(1)
    println!("> {:?}", sequence.next()); // Some(2)
    println!("> {:?}", sequence.next()); // None (迭代结束)

    // `for` 循环通过 Iterator 运行，直到返回 `None`。
    // 每一个 `Some` 值都会被自动解包并绑定到变量 `i` 上。
    println!("Iterate through 0..3 using 'for'");
    for i in 0..3 {
        println!("> {}", i);
    }

    // `take(n)` 方法将一个迭代器缩减为其前 `n` 项。
    println!("The first four terms of the Fibonacci sequence are:");
    for i in fibonacci().take(4) {
        println!("> {}", i);
    }

    // `skip(n)` 方法通过丢弃前 `n` 项来缩短迭代器。
    println!("The next four terms of the Fibonacci sequence are:");
    for i in fibonacci().skip(4).take(4) {
        println!("> {}", i);
    }

    let array = [1u32, 3, 3, 7];

    // `iter` 方法在数组或切片上产生一个迭代器。
    println!("Iterate the following array {:?}", &array);
    // 语法糖 for结构隐式调用方法into_iter()，将数组转换为迭代器。
    for i in array.iter() {
        println!("> {}", i);
    }
}