// ch19_std_library_types/src/bin/06_result.rs

mod checked {
    // ==========================================
    // 1. 领域错误建模 (Domain Error Modeling)
    // ==========================================
    // 我们希望捕获的数学运算“错误”枚举
    #[derive(Debug)]
    pub enum MathError {
        DivisionByZero,
        NonPositiveLogarithm,
        NegativeSquareRoot,
    }

    // ==========================================
    // 2. 类型别名 (Type Aliasing)
    // ==========================================
    // 将通用的 Result<f64, MathError> 简写为 MathResult
    pub type MathResult = Result<f64, MathError>;

    // 除法运算：捕获除以零错误
    pub fn div(x: f64, y: f64) -> MathResult {
        if y == 0.0 {
            // 操作失败：返回用 Err 包裹的具体失败原因
            Err(MathError::DivisionByZero)
        } else {
            // 操作合法：返回用 Ok 包裹的成功计算结果
            Ok(x / y)
        }
    }

    // 开方运算：捕获负数开方错误
    pub fn sqrt(x: f64) -> MathResult {
        if x < 0.0 {
            Err(MathError::NegativeSquareRoot)
        } else {
            Ok(x.sqrt())
        }
    }

    // 自然对数运算：捕获非正数求对数错误（定义域必须 x > 0）
    pub fn ln(x: f64) -> MathResult {
        if x <= 0.0 {
            Err(MathError::NonPositiveLogarithm)
        } else {
            Ok(x.ln())
        }
    }
}

// ==========================================
// 3. 多层模式匹配金字塔 (The Match Pyramid)
// ==========================================
// 计算目标：`op(x, y)` 等价于 `sqrt(ln(x / y))`
fn op(x: f64, y: f64) -> f64 {
    // 【底层慢动作解密：嵌套 match】
    // 这是一个标准的三层 match 金字塔（Pyramid of Doom）：
    // 每一个步骤的产物都是 Result，要拿到成功值必须层层剥开！
    match checked::div(x, y) {
        Err(why) => panic!("{:?}", why),
        Ok(ratio) => match checked::ln(ratio) {
            Err(why) => panic!("{:?}", why),
            Ok(ln) => match checked::sqrt(ln) {
                Err(why) => panic!("{:?}", why),
                Ok(sqrt) => sqrt, // 最终三个步骤均成功，返回计算出的裸浮点数
            },
        },
    }
}

fn main() {
    // ==========================================
    // 4. 执行与数学逻辑推演
    // ==========================================
    // 官方代码提问：Will this fail?（这会失败崩溃吗？）
    // 【微观数学慢动作回放】：
    // 1. checked::div(1.0, 10.0) -> 返回 Ok(0.1)
    // 2. checked::ln(0.1) -> ln(0.1) ≈ -2.302585
    //    因为 0.1 > 0.0，所以 ln 函数执行成功，返回 Ok(-2.302585...)
    // 3. checked::sqrt(-2.302585...)
    //    由于输入小于 0.0，触发分支：Err(MathError::NegativeSquareRoot)！
    // 4. 最内层的 match 命中 Err 分支，直接调用 panic! 崩溃退出！
    println!("{}", op(1.0, 10.0));
}