// src/bin/09_supertraits.rs

trait Person {
    fn name(&self) -> String;
}

// `Person` 是 `Student` 的超特征（Supertrait）。
// 实现 `Student` 要求必须同时实现 `Person`。
trait Student: Person {
    fn university(&self) -> String;
}

trait Programmer {
    fn fav_language(&self) -> String;
}

// `CompSciStudent`（计算机科学学生）是 `Programmer` 和 `Student` 两者的子特征（Subtrait）。
// 实现 `CompSciStudent` 要求必须同时实现这两个超特征。
trait CompSciStudent: Programmer + Student {
    fn git_username(&self) -> String;
}

// 接收一个 CompSciStudent 特征对象的函数，
// 由于超特征的存在，它可以直接调用来自 Programmer、Student 和 Person 的所有方法。
fn comp_sci_student_greeting(student: &dyn CompSciStudent) -> String {
    format!(
        "My name is {} and I attend {}. My favorite language is {}. My Git username is {}.",
        student.name(),
        student.university(),
        student.fav_language(),
        student.git_username()
    )
}

struct CSStudent {
    name: String,
    university: String,
    fav_language: String,
    git_username: String,
}

impl Programmer for CSStudent {
    fn fav_language(&self) -> String {
        self.fav_language.clone()
    }
}

impl Student for CSStudent {
    fn university(&self) -> String {
        self.university.clone()
    }
}

impl Person for CSStudent {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl CompSciStudent for CSStudent {
    fn git_username(&self) -> String {
        self.git_username.clone()
    }
}

fn main() {
    let student = CSStudent {
        name: String::from("Alice"),
        university: String::from("MIT"),
        fav_language: String::from("Rust"),
        git_username: String::from("alice_codes"),
    };

    let greeting = comp_sci_student_greeting(&student);
    println!("{}", greeting);
}