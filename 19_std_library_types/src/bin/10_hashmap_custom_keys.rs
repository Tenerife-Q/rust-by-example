// ch19_std_library_types/src/bin/10_hashmap_custom_keys.rs

use std::collections::HashMap;

// ==========================================
// 1. 自定义 Key 结构体与 Trait 派生
// ==========================================
// 【底层契约】：
// 作为 HashMap 的 Key，必须满足：
// 1. PartialEq: 允许进行 == 比较。
// 2. Eq: 保证自反性 (x == x 永远成立)，没有任何浮点数诡异行为。
// 3. Hash: 能够被喂进散列算法生成哈希值。
// 生命周期 `'a` 表明该结构体持有外部文本的切片引用，存活时间受限于原字符串。
#[derive(PartialEq, Eq, Hash)]
struct Account<'a> {
    username: &'a str,
    password: &'a str,
}

// 登录成功后返回的关联信息（作为 Value，无需实现 Hash）
struct AccountInfo<'a> {
    name: &'a str,
    email: &'a str,
}

// ==========================================
// 2. 类型别名
// ==========================================
// 优雅地精简带生命周期的哈希表类型
type Accounts<'a> = HashMap<Account<'a>, AccountInfo<'a>>;

// ==========================================
// 3. 模拟登录认证函数
// ==========================================
fn try_logon<'a>(accounts: &Accounts<'a>, username: &'a str, password: &'a str) {
    println!("Username: {}", username);
    println!("Password: {}", password);
    println!("Attempting logon...");

    // 现场构造一个用于查表的临时 Key 结构体
    let logon = Account {
        username,
        password,
    };

    // 【底层慢动作解密：复合键查表】：
    // 1. `accounts.get(&logon)`：传入 `&logon` 借用指针。
    // 2. 计算 logon 的复合哈希值（username + password）。
    // 3. 定位到 Swiss Table 的桶中。
    // 4. 调用 `PartialEq::eq` 精准比对两个字段是否完全一致。
    match accounts.get(&logon) {
        Some(account_info) => {
            println!("Successful logon!");
            println!("Name: {}", account_info.name);
            println!("Email: {}", account_info.email);
        }
        _ => println!("Login failed!"),
    }
}

fn main() {
    let mut accounts: Accounts = HashMap::new();

    // 构造存储在数据库/内存中的账号 Key
    let account = Account {
        username: "j.everyman",
        password: "password123",
    };

    // 构造关联的用户画像 Value
    let account_info = AccountInfo {
        name: "John Everyman",
        email: "j.everyman@email.com",
    };

    // 【底层所有权转移】：
    // 将结构体 account 和 account_info 的所有权移动到 HashMap 中托管。
    accounts.insert(account, account_info);

    // 测试用例 1：密码打错（psasword123），哈希或 Eq 比对不一致，登录失败
    try_logon(&accounts, "j.everyman", "psasword123");

    // 测试用例 2：账号密码完全吻合，成功拿到 AccountInfo 的只读借用并打印
    try_logon(&accounts, "j.everyman", "password123");
}