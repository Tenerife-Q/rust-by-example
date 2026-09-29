// 文件位置: ch04_variable_bindings/src/bin/05_freezing.rs
// 调试命令: cargo run -p ch04_variable_bindings --bin 05_freezing

fn main() {
    // -----------------------------------------------------------------
    // 1. 声明外部可变变量 (Outer Mutable Binding)
    // -----------------------------------------------------------------
    let mut _mutable_integer = 7i32;

    {
        // -------------------------------------------------------------
        // 2. 用不可变绑定遮蔽同名变量 -> 触发冻结 (Freezing)
        // -------------------------------------------------------------
        // 此时 _mutable_integer 被重新绑定为不可变！
        let _mutable_integer = _mutable_integer;

        // 错误尝试：在冻结状态下尝试修改数据（解开下一行注释将编译报错 [E0384]）
        // _mutable_integer = 50; // Error! _mutable_integer is frozen in this scope

        println!("Inside inner block (frozen): {}", _mutable_integer);
    } // 内部不可变绑定出局 (Goes out of scope)，冻结状态解除！

    // -----------------------------------------------------------------
    // 3. 离开内部作用域 -> 解冻 (Unfrozen)
    // -----------------------------------------------------------------
    // 重新恢复对外部可变绑定的操作能力
    _mutable_integer = 3;

    println!("Outside inner block (unfrozen): {}", _mutable_integer);
}