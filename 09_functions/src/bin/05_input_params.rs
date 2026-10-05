// 9.3.2 As input parameters 闭包作为输入参数
// 深度剖析：闭包泛型语法拆解、Fn / FnMut / FnOnce 三大 Trait 的权限与继承关系

// ============================================================================
// 【语法拆解小手册：如何阅读闭包作为参数的函数】
//
// 例子：fn apply<F>(f: F) where F: FnOnce() { f(); }
// 1. `fn apply`     : 定义一个普通函数 apply。
// 2. `<F>`          : 声明一个泛型占位符 F（代表某种未知的闭包匿名类型）。
// 3. `(f: F)`       : 函数接收一个名为 f 的参数，类型就是这个未知类型 F。
// 4. `where F: ...` : 限制条件（Trait Bound），要求传入的闭包 F 必须实现指定的闭包 Trait。
// 5. `{ f(); }`     : 函数体内部，像调用普通函数一样执行 f()。
//
// ----------------------------------------------------------------------------
// 【三大 Trait 核心区别对照表】
//
// | Trait 约束 | 底层调用签名           | 闭包内部权限                     | 函数内部可以对其做的事         |
// | :--------- | :--------------------- | :------------------------------- | :----------------------------- |
// | `FnOnce`   | `call_once(self)`      | 内部可销毁/转移变量 (如 drop)    | **最多只能调用一次**           |
// | `FnMut`    | `call_mut(&mut self)`  | 内部可修改变量 (如 count += 1)   | 可多次调用，每次改变闭包内部状态|
// | `Fn`       | `call(&self)`          | 内部仅只读访问变量 (如 println!) | **最安全，可并发多次重复调用** |
//
// 继承链关系：Fn 满足 FnMut，FnMut 满足 FnOnce (Fn: FnMut, FnMut: FnOnce)
// ============================================================================

use std::mem;

// 1. 接收 FnOnce 闭包的函数：内部至少/只能承诺调用一次 f
fn apply<F>(f: F)
where
    F: FnOnce(),
{
    f();
}

// 2. 接收 Fn 闭包的函数：要求 f 必须是无侧作用的只读闭包（可多次 safe 调用）
fn apply_to_3<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(3)
}

// 3. 补充情况：接收 FnMut 闭包的函数（允许闭包内部修改状态）
fn do_twice<F>(mut f: F)
where
    F: FnMut(),
{
    f(); // 第一次调用，改变闭包内部状态
    f(); // 第二次调用，再次改变闭包内部状态
}

fn main() {
    let greeting = "hello";
    let mut farewell = "goodbye".to_owned();// to_owned() 将 &str 转为 String，便于后续修改 

    // -------------------------------------------------------------------------
    // 情况 1：同时包含 &T、&mut T 和 Drop(T) 的复杂闭包 -> 被推导为 FnOnce
    // -------------------------------------------------------------------------
    let diary = || {
        // a) 只读访问 greeting (&greeting) -> 需要 Fn 权限
        println!("I said {}.", greeting);

        // b) 修改 farewell (push_str) -> 需要 FnMut 权限
        farewell.push_str("!!!");
        println!("Then I screamed {}.", farewell);

        println!("Now I can sleep. zzzzz");

        // c) 销毁/转移 farewell (mem::drop) -> 需要 FnOnce 权限！
        // 关键点：根据“最激进操作原则”，因为包含了 drop(farewell)，
        // 整个 diary 闭包被编译器判定为只能实现 FnOnce！
        mem::drop(farewell);
    };

    // apply 函数要求 F: FnOnce()
    // diary 实现了 FnOnce，符合 Trait 约束，安全传入
    apply(diary);

    // 【二次调用拦截尝试】：
    // apply(diary); 
    // 报错：use of moved value: `diary`
    // 原因：apply(diary) 以按值（Value）方式消耗了 diary 结构体，闭包在第一次调用后已被销毁！

    // -------------------------------------------------------------------------
    // 情况 2：纯计算无侧作用闭包 -> 被推导为 Fn (同时实现 FnMut 和 FnOnce)
    // -------------------------------------------------------------------------
    let double = |x| 2 * x;

    // apply_to_3 要求 F: Fn(i32) -> i32，double 完全满足
    println!("3 doubled: {}", apply_to_3(double));

    // -------------------------------------------------------------------------
    // 情况 3：包含状态修改的闭包 -> 被推导为 FnMut
    // -------------------------------------------------------------------------
    let mut count = 0;
    let mut accumulator = || {
        count += 1;
        println!("Current count: {}", count);
    };

    // do_twice 函数要求 F: FnMut()
    // accumulator 修改了外部 count，实现了 FnMut，可以传入并被重复调用两次！
    do_twice(accumulator);

    // 【类型不匹配拦截演示（如果取消注释）：】
    // 假设我们尝试把 diary 传给要求 FnMut 的 do_twice 函数：
    // do_twice(diary); 
    // 编译器会明确报错：
    // expected a closure that implements the `FnMut` trait, but this closure only implements `FnOnce`
    // 原因：FnMut 不允许在闭包内部 drop 销毁变量！
}