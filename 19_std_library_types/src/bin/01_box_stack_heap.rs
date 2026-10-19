// ch19_std_library_types/src/bin/01_box_stack_heap.rs

use std::mem;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

// 矩形可以通过左上角和右下角在空间中的位置来指定
#[allow(dead_code)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn origin() -> Point {
    Point { x: 0.0, y: 0.0 }
}

fn boxed_origin() -> Box<Point> {
    // 【底层慢动作解密：Box::new】
    // 1. 调用底层的堆内存分配器，申请 16 bytes (两个 f64) 的连续堆空间。
    // 2. 将 Point { x: 0.0, y: 0.0 } 写入这块堆内存。
    // 3. 返回一个指向该堆内存的指针。这个指针自身在栈上占用 8 bytes (64位系统)。
    Box::new(Point { x: 0.0, y: 0.0 })
}

fn main() {
    // (所有的类型标注都不是必需的，此处为了清晰教学而加上)
    
    // ==========================================
    // 1. 栈分配变量 (Stack allocated variables)
    // ==========================================
    let point: Point = origin();
    
    let rectangle: Rectangle = Rectangle {
        top_left: origin(),
        bottom_right: Point { x: 3.0, y: -4.0 }
    };

    // ==========================================
    // 2. 堆分配变量 (Heap allocated rectangle)
    // ==========================================
    // 这里将整整一个 Rectangle（32 bytes）分配到了堆上，
    // 栈上的 `boxed_rectangle` 只是一个 8 bytes 的指针。
    let boxed_rectangle: Box<Rectangle> = Box::new(Rectangle {
        top_left: origin(),
        bottom_right: Point { x: 3.0, y: -4.0 },
    });

    // 函数的返回值也可以被装箱（Boxed）
    let boxed_point: Box<Point> = Box::new(origin());

    // ==========================================
    // 3. 双重解引用/间接寻址 (Double indirection)
    // ==========================================
    // `boxed_origin()` 已经返回了一个 Box<Point>，
    // 再套一层 Box::new，意味着在堆上开辟了 8 字节存另外一个堆指针。
    // 这在内存布局上是：栈指针 -> 堆指针 -> 实际堆数据
    let box_in_a_box: Box<Box<Point>> = Box::new(boxed_origin());

    // ==========================================
    // 4. 内存大小检测揭秘
    // ==========================================
    // `mem::size_of_val` 返回参数指向的数据在内存中所占的字节数。
    
    // 一个 f64 是 8 字节，Point 有两个 f64，因此占据 16 字节。
    println!("Point occupies {} bytes on the stack",
             mem::size_of_val(&point));
             
    // Rectangle 包含两个 Point，16 * 2 = 32 字节。
    println!("Rectangle occupies {} bytes on the stack",
             mem::size_of_val(&rectangle));

    // box size == pointer size (在 64 位机器上，指针永远是 8 字节)
    // 无论 Box 包装的是 16 字节的 Point 还是 32 字节的 Rectangle，
    // 它在栈上作为“指针”所占用的空间大小始终是固定的。
    println!("Boxed point occupies {} bytes on the stack",
             mem::size_of_val(&boxed_point));
    println!("Boxed rectangle occupies {} bytes on the stack",
             mem::size_of_val(&boxed_rectangle));
    println!("Boxed box occupies {} bytes on the stack",
             mem::size_of_val(&box_in_a_box));

    // ==========================================
    // 5. 解引用 (Dereferencing)
    // ==========================================
    // 【底层脱糖机制】：`*` 操作符底层实际上调用了 `Deref` trait 的 `deref` 方法。
    // 这里将堆上的数据完整拷贝到了栈上的 `unboxed_point` 变量中。
    // 因为 Point 派生了 `Copy` trait，所以这里发生的是按位复制，而不是所有权转移。
    let unboxed_point: Point = *boxed_point;
    println!("Unboxed point occupies {} bytes on the stack",
             mem::size_of_val(&unboxed_point));

} // <-- 【所有权与 Drop 机制触发点】
  // main 结束时，所有变量离开作用域：
  // 1. `unboxed_point` 栈内存直接被回收。
  // 2. `box_in_a_box` 被 Drop -> 自动 free 第一层堆内存，触发内层 Box Drop -> 释放最底层的 Point 堆内存。
  // 3. `boxed_point` 触发 Drop，释放堆区 Point 内存。
  // 4. `boxed_rectangle` 触发 Drop，释放堆区 Rectangle 内存。
  // 5. `rectangle`, `point` 栈内存被回收。