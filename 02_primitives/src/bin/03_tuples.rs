// ch02_primitives/src/bin/03_tuples.rs
use std::fmt;

// 1. 元组作为函数参数与返回值
fn reverse(pair: (i32, bool)) -> (bool, i32) {
    let (int_param, bool_param) = pair;
    (bool_param, int_param)
}

// 2. 为 Activity 准备的元组结构体 (Tuple Struct)
#[derive(Debug)]
struct Matrix(f32, f32, f32, f32);

// 【Activity 1】: 为 Matrix 实现 fmt::Display
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({} {})\n({} {})", self.0, self.1, self.2, self.3)
    }
}

// 【Activity 2】: 实现矩阵转置函数 transpose
// 将 (a, b, c, d) 转换为 (a, c, b, d)
fn transpose(matrix: Matrix) -> Matrix {
    Matrix(matrix.0, matrix.2, matrix.1, matrix.3)
}

fn main() {
    // 基础元组使用
    let long_tuple = (
        1u8, 2u16, 3u32, 4u64, -1i8, -2i16, -3i32, -4i64, 0.1f32, 0.2f64, 'a', true,
    );

    // 元组索引访问
    println!("Long tuple first value: {}", long_tuple.0);
    println!("Long tuple second value: {}", long_tuple.1);

    // 嵌套元组
    let tuple_of_tuples = ((1u8, 2u16, 2u32), (4u64, -1i8), -2i16);
    println!("tuple of tuples: {:?}", tuple_of_tuples);

    // 【踩坑点 1】：超过 12 个元素的元组无法自动 Debug 打印
    // 取消下面两行的注释，观察编译器的 Trait 报错
    // let too_long_tuple = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    // println!("Too long tuple: {:?}", too_long_tuple);

    // 区分单元素元组与普通括号表达式
    println!("One element tuple: {:?}", (5u32,));
    println!("Just an integer in parentheses: {:?}", (5u32));

    // 解构绑定
    let tuple = (1, "hello", 4.5, true);
    let (a, b, c, d) = tuple;
    println!("Destructured: {:?}, {:?}, {:?}, {:?}", a, b, c, d);

    // 运行 Activity 逻辑
    let matrix = Matrix(1.1, 1.2, 2.1, 2.2);
    
    println!("\n--- Activity 验证 ---");
    println!("Debug 输出: {:?}", matrix);
    println!("Display 输出:\n{}", matrix);
    println!("Transpose 输出:\n{}", transpose(matrix));
}