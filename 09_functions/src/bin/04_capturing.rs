// 9.3.1 Capturing 捕获方式 & move 关键字
// 深度剖析：隐式结构体内存布局、Borrow Checker 独占生命周期与 move / FnOnce 底层机制

// ============================================================================
// 【核心底层机制复盘与总结】
//
// 1. 闭包的本质（隐式匿名结构体）：
//    Rust 闭包并不是简单的函数指针，而是编译器在后台生成的隐式 struct：
//    - 捕获的变量 -> 成为 struct 的字段（类型为 &T、&mut T 或 T）
//    - 闭包的代码 -> 成为 struct 实现 Fn / FnMut / FnOnce trait 的方法体
//
// 2. 不可变借用捕获（&T）：
//    - 隐式结构体布局：struct Closure<'a> { color: &'a String }
//    - 内存语义：结构体存只读指针，属于共享借用（Shared Borrow）。
//    - 生命周期：因为是共享借用，闭包调用不影响外部继续进行只读借用（&T）。
//
// 3. 可变借用捕获（&mut T）：
//    - 隐式结构体布局：struct Closure<'a> { count: &'a mut i32 }
//    - 内存语义：结构体持有外部变量的独占可变指针（Exclusive Borrow）。
//    - 生命周期冲突：只要闭包在后续生命周期中还要被调用，该独占借用就一直有效。
//      在此期间，外部绝对禁止进行任何读写借用！直到闭包最后一次调用结束。
//    - 注意：闭包变量本身必须声明为 `mut inc`，因为调用 closure 会修改结构体内部状态。
//
// 4. 按值消费捕获（T & FnOnce）：
//    - 隐式结构体布局：struct Closure { movable: Box<i32> }
//    - 内存语义：结构体直接拥有数据的所有权（Move）。
//    - 为什么不能二次调用：闭包体内调用了 mem::drop(self.movable)，迫使该闭包实现 FnOnce。
//      调用时底层方法签名为 call_once(self)，会按值消耗（Drop）整个闭包结构体本身！
//      结构体销毁后，再次调用就会触发 use of moved value 编译报错。
//
// 5. move 关键字与 Fn / FnOnce 的真正区别：
//    - `move` 仅仅控制“如何捕获”（强制将外部变量所有权移入闭包结构体字段中）。
//    - 闭包能否“多次调用”，取决于闭包体内部是否销毁了内部字段：
//      a) move 捕获 + 内部未销毁字段（如 contains） -> 实现 Fn，可多次重复调用。
//      b) 捕获 + 内部销毁字段（如 drop） -> 实现 FnOnce，只能调用一次。
// ============================================================================

use std::mem;

fn main() {
    // =========================================================================
    // 1. 不可变借用捕获（By Reference: &T）
    // =========================================================================
    let color = String::from("green");

    // 编译器后台隐式生成：struct __PrintClosure<'a> { color: &'a String }
    // println! 只需要 &String，因此推导为不可变借用
    let print = || println!("`color`: {}", color);

    // 调用闭包（隐式传入 &print 结构体引用）
    print();

    // 共享借用法则：print 结构体内部存的是 &color，外部仍可安全地建立新的不可变借用
    let _reborrow = &color;
    print();

    // 在 print 闭包最后一次调用使用完毕后，color 的所有权才可以被转移
    let _color_moved = color;

    // =========================================================================
    // 2. 可变借用捕获（By Mutable Reference: &mut T）
    // =========================================================================
    let mut count = 0;

    // 编译器后台隐式生成：struct __IncClosure<'a> { count: &'a mut i32 }
    // 内部修改 count 迫使闭包捕获 &mut count。调用 inc() 会修改结构体引用的状态，故 inc 须声明为 mut
    let mut inc = || {
        count += 1;
        println!("`count`: {}", count);
    };

    // 第一次调用可变闭包
    inc();

    // 【生命周期冲突演示】：
    // 因为后面还有第二次 inc() 调用，`inc` 结构体持有的 &mut count 独占借用在此时依然生效！
    // 根据独占借用法则，此时外部如果尝试借用 count（哪怕是只读借用），都会触发编译报错：
    // let _reborrow = &count; // 取消注释报错：cannot borrow `count` as immutable because it is also borrowed as mutable

    // 第二次调用可变闭包
    inc();

    // inc 闭包在此之后彻底不再使用，其持有的 &mut count 借用生命周期终止！
    // 外部现在可以重新对 count 进行可变/不可变借用
    let _count_reborrowed = &mut count;

    // =========================================================================
    // 3. 按值转移/消费捕获（By Value / Move & FnOnce）
    // =========================================================================
    let movable = Box::new(3);

    // 编译器后台隐式生成：struct __ConsumeClosure { movable: Box<i32> }
    // mem::drop(movable) 消费了 movable 的所有权，使得闭包仅实现 FnOnce(self)
    let consume = || {
        println!("`movable`: {:?}", movable);
        mem::drop(movable);
    };

    // 调用 consume() 时，底层等价于 FnOnce::call_once(consume)
    // 整个 consume 闭包结构体本身被按值移入方法并销毁（Drop）
    consume();

    // 【二次调用演示】：
    // consume 结构体已不复存在，再次调用会直接报错：
    // consume(); // 取消注释报错：use of moved value: `consume`

    // =========================================================================
    // 4. 显式使用 move 关键字：区别“捕获所有权”与“多次调用”
    // =========================================================================
    let haystack = vec![1, 2, 3];

    // 编译器后台隐式生成：struct __ContainsClosure { haystack: Vec<i32> }
    // move 强制将 haystack 的所有权转移存入结构体中（外层 haystack 变量失效）
    let contains = move |needle: &i32| haystack.contains(needle);

    // 虽然 haystack 所有权已被移入闭包结构体，但闭包内部仅只读访问 self.haystack
    // 因此该闭包实现了 Fn，依然可以被多次重复调用！
    println!("{}", contains(&1));
    println!("{}", contains(&4));
    // 这里contains(&T)表示闭包的参数 needle 是一个不可变引用，闭包内部只读访问 haystack，因此可以多次调用。
    // contains(&1) 和 contains(&4) 都是对闭包的调用，
    // 闭包内部使用了 haystack.contains(needle) 来检查 haystack 中是否包含 needle。

    // 【外层变量转移冲突演示】：
    // haystack 已在 move 时移入了 contains 结构体中，主函数作用域内的 haystack 已失效
    // println!("There're {} elements in vec", haystack.len()); // 取消注释报错：borrow of moved value: `haystack`
}