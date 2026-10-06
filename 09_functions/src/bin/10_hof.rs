// 9.4 Higher Order Functions 高阶函数 (HOF)
// 深度剖析：高阶函数链式组合器 map / take_while / filter / fold 与零成本抽象

// 定义一个普通的辅助判定函数 (非闭包)
fn is_odd(n: u32) -> bool {
    n % 2 != 0
}

fn main() {
    println!("Find the sum of all the numbers with odd squares under 1000");
    let upper = 1000;

    // =========================================================================
    // 1. 传统命令式风格 (Imperative approach)
    // =========================================================================
    let mut acc = 0;
    // (0..) 生成一个无限递增的自然数序列迭代器
    for n in 0.. {
        let n_squared = n * n;

        if n_squared >= upper {
            break; // 超出上限，中断循环
        } else if is_odd(n_squared) {
            acc += n_squared; // 累加奇数平方
        }
    }
    println!("imperative style: {}", acc);

    // =========================================================================
    // 2. 函数式高阶函数风格 (Functional HOF approach)
    // =========================================================================
    // 通过链式组合高阶函数，声明式地表达计算逻辑：
    let sum_hof: u32 = (0..)
        .map(|n| n * n)                             // HOF 1: map 映射 (计算平方)
        .take_while(|&n_squared| n_squared < upper) // HOF 2: take_while 条件截断
        .filter(|&n_squared| is_odd(n_squared))     // HOF 3: filter 过滤 (直接传入函数名 is_odd 作为闭包参数!)
        .fold(0, |sum, item| sum + item);           // HOF 4: fold 归纳求和 (等价于 .sum())

    println!("functional style: {}", sum_hof);

    // 验证两种方式算出的结果绝对一致
    assert_eq!(acc, sum_hof);
}

