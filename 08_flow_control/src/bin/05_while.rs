//  ch08_flow_control/src/bin/05_while.rs
// ! 8.3 while 循环精读
// ! 
// ! 重点解析：
// ! 1. while 后面跟 bool 类型的条件表达式。
// ! 2. 经典算法题 FizzBuzz 的循环实现。

fn main() {
    let mut n = 1; 

    //  当 n 小于 101 时持续循环
    while n < 101 {
        if n % 15 == 0 {
            println!("fizzbuzz"); 
        } else if n % 3 == 0 { 
            println!("fizz"); 
        } else if n % 5 == 0 { 
            println!("buzz"); 
        } else {
            println!("{}", n); 
        }

        //  计数器自增
        n += 1; 
    }
}