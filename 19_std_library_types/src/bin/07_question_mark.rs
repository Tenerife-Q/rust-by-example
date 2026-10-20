// ch19_std_library_types/src/bin/07_question_mark.rs

mod checked {
    #[derive(Debug)]
    pub enum MathError {
        DivisionByZero,
        NonPositiveLogarithm,
        NegativeSquareRoot,
    }

    pub type MathResult = Result<f64, MathError>;

    pub fn div(x: f64, y: f64) -> MathResult {
        if y == 0.0 {
            Err(MathError::DivisionByZero)
        } else {
            Ok(x / y)
        }
    }

    pub fn sqrt(x: f64) -> MathResult {
        if x < 0.0 {
            Err(MathError::NegativeSquareRoot)
        } else {
            Ok(x.sqrt())
        }
    }

    pub fn ln(x: f64) -> MathResult {
        if x <= 0.0 {
            Err(MathError::NonPositiveLogarithm)
        } else {
            Ok(x.ln())
        }
    }

    // ==========================================
    // 1. 中间计算函数：用 `?` 彻底消灭嵌套
    // ==========================================
    // 对比上一节 20 行的 match 金字塔，这里仅仅用了 3 行！
    fn op_(x: f64, y: f64) -> MathResult {
        // 【底层脱糖执行流】：
        // 1. 如果 `div` "失败"，则其 Err(DivisionByZero) 将被直接提前 `return`
        let ratio = div(x, y)?;

        // 2. 如果 `ln` "失败"，则其 Err(NonPositiveLogarithm) 将被直接提前 `return`
        let ln = ln(ratio)?;

        // 3. 最终一步直接返回 sqrt(ln) 的计算结果（本身也是一个 MathResult）
        sqrt(ln)
    }

    // ==========================================
    // 2. 面向用户的公共展示函数
    // ==========================================
    // 在这个函数里，集中统一处理 op_ 抛出来的所有可能错误
    pub fn op(x: f64, y: f64) {
        match op_(x, y) {
            // 将领域错误枚举精准转换为面向人类的报错信息
            Err(why) => panic!("{}", match why {
                MathError::NonPositiveLogarithm
                    => "logarithm of non-positive number",
                MathError::DivisionByZero
                    => "division by zero",
                MathError::NegativeSquareRoot
                    => "square root of negative number",
            }),
            Ok(value) => println!("{}", value),
        }
    }
}

fn main() {
    // ==========================================
    // 3. 执行推演与短路触发点
    // ==========================================
    // 【微观慢动作跟踪】：
    // 1. 进入 checked::op(1.0, 10.0)
    // 2. 调用 checked::op_(1.0, 10.0)
    //    -> div(1.0, 10.0)?   => Ok(0.1)，解包得到 ratio = 0.1
    //    -> ln(0.1)?          => Ok(-2.302585...)，解包得到 ln = -2.302585...
    //    -> sqrt(-2.302585...) => 内部返回 Err(MathError::NegativeSquareRoot)
    // 3. 返回给 op 函数，命中 Err 分支，触发 panic 并打印精确错误描述！
    checked::op(1.0, 10.0);
}