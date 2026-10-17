// ==============================================================================
// 章节：18.3.1 Unpacking options with ? (对应 PDF Page 7-8)
// 
// 【核心机制精读总结】：
// 1. ? 操作符在 Option 上的语义：
//    - 若值为 Some(v)，则原地解包，返回内部值 v 给当前表达式，继续向后执行；
//    - 若值为 None，则发生“提前返回”（Early Return），立刻终止当前函数的后续逻辑，
//      直接向调用方返回 None。
// 
// 2. 编译期脱糖模型：
//    let val = expr?;
//    ↓↓↓ 等价于脱糖为 ↓↓↓
//    let val = match expr {
//        Some(inner) => inner,
//        None => return None,
//    };
// 
// 3. 链式调用的威力：
//    在深层嵌套的结构体体系中（如 a.b?.c?.d?.value），若不使用 ?，开发者被迫写出
//    多重嵌套的 match 分支（箭头型反模式 Arrow Anti-Pattern）。
//    ? 操作符将多层深渊拍平成单行链式流水线，只要中间任意环节缺损（None），整体立即短路退出。
// ==============================================================================

/// 示例 1：基础算术解包（PDF Page 7 官方原型）
fn next_birthday(current_age: Option<u8>) -> Option<String> {
    // 关键点：若 current_age 为 None，此处直接 return None；
    // 若为 Some(age)，则将 age (u8) 取出赋给 next_age
    let next_age: u8 = current_age? + 1;
    Some(format!("Next year I will be {}", next_age))
}

// 示例 2：深层结构嵌套链式寻址（PDF Page 8 官方模型）

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct PhoneNumber {
    area_code: Option<u8>,
    number: u32,
}

#[derive(Clone, Copy)]
struct Job {
    phone_number: Option<PhoneNumber>,
}

struct Person {
    job: Option<Job>,
}

impl Person {
    /// 方式 A：反面教材 —— 不使用 ?，采用传统嵌套 match 处理
    /// 这种写法层层缩进，被称为“末日金字塔（Pyramid of Doom）”，维护成本极高
    fn work_phone_area_code_cumbersome(&self) -> Option<u8> {
        match self.job {
            Some(job) => match job.phone_number {
                Some(phone) => match phone.area_code {
                    Some(code) => Some(code),
                    None => None,
                },
                None => None,
            },
            None => None,
        }
    }

    /// 方式 B：优雅范式 —— 充分利用 ? 操作符进行链式短路导航
    /// 每一跳只要为 None，整个函数就立刻终止并返回 None
    fn work_phone_area_code(&self) -> Option<u8> {
        self.job?.phone_number?.area_code
    }
}

fn main() {
    println!("=== 1. 测试 next_birthday 基础 ? 短路 ===");
    println!("有年龄: {:?}", next_birthday(Some(20))); // Some("Next year I will be 21")
    println!("无年龄: {:?}", next_birthday(None));     // None

    println!("\n=== 2. 测试深层嵌套结构体的 ? 导航 ===");
    // 构造一个完整的对象实例
    let full_person = Person {
        job: Some(Job {
            phone_number: Some(PhoneNumber {
                area_code: Some(61),
                number: 439222222,
            }),
        }),
    };

    // 构造一个缺失区号（area_code 为 None）的对象
    let no_area_code_person = Person {
        job: Some(Job {
            phone_number: Some(PhoneNumber {
                area_code: None,
                number: 439222222,
            }),
        }),
    };

    // 构造一个没有工作（job 为 None）的对象
    let unemployed_person = Person { job: None };

    // 验证繁琐 match 与优雅 ? 的行为完全一致
    assert_eq!(full_person.work_phone_area_code(), Some(61));
    assert_eq!(full_person.work_phone_area_code_cumbersome(), Some(61));

    // 验证短路行为：
    assert_eq!(no_area_code_person.work_phone_area_code(), None);
    assert_eq!(unemployed_person.work_phone_area_code(), None);

    println!("完整对象查询结果: {:?}", full_person.work_phone_area_code());
    println!("无区号对象查询结果: {:?}", no_area_code_person.work_phone_area_code());
    println!("无工作对象查询结果: {:?}", unemployed_person.work_phone_area_code());

    println!("\n=== 04_option_question_mark 验证通过！ ===");
}