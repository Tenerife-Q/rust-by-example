// src/bin/06_borrowing_mutability.rs
// 第 15 章：作用域规则 - 15.6 借用中的可变性 (Mutability)

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct Book {
    author: &'static str,
    title: &'static str,
    year: u32,
}

// 接收不可变引用
fn borrow_book(book: &Book) {
    println!("> [borrow_book] 不可变借用：《{}》({} 年版)", book.title, book.year);
}

// 接收可变引用，并修改年份
fn new_edition(book: &mut Book) {
    book.year = 2014;
    println!("> [new_edition] 可变借用修改成功：《{}》更新为 {} 年版", book.title, book.year);
}

fn main() {
    println!("=== 2. 借用中的可变性演示 ===");

    let immutabook = Book {
        author: "Douglas Hofstadter",
        title: "Gödel, Escher, Bach",
        year: 1979,
    };

    // 创建一个可变拷贝
    let mut mutabook = immutabook;

    // 1. 不可变地借用不可变对象
    borrow_book(&immutabook);

    // 2. 不可变地借用可变对象
    borrow_book(&mutabook);

    // 3. 可变地借用可变对象并修改
    new_edition(&mut mutabook);

    // 编译错误示范（若取消注释会报错）：
    // 不能将不可变对象作为可变引用借用
    // new_edition(&mut immutabook);
}