// src/bin/01_traits.rs

struct Sheep {
    naked: bool,
    name: &'static str,
}

trait Animal {
    // 关联函数签名；'Self' 指代实现该特征的具体类型
    fn new(name: &'static str) -> Self;

    // 实例方法签名；这些方法将返回一个字符串
    fn name(&self) -> &'static str;
    fn noise(&self) -> &'static str;

    // 特征可以提供带有默认实现的方法
    fn talk(&self) {
        println!("{} says {}", self.name(), self.noise());
    }
}

impl Sheep {
    fn is_naked(&self) -> bool {
        self.naked
    }

    fn shear(&mut self) {
        if self.is_naked() {
            // 实现者方法可以使用实现者的特征方法
            println!("{} is already naked...", self.name());
        } else {
            println!("{} gets a haircut!", self.name);
            self.naked = true;
        }
    }
}

// 为 Sheep 数据类型实现 Animal 特征
impl Animal for Sheep {
    // 这里的 `Self` 是实现者类型：Sheep
    fn new(name: &'static str) -> Sheep {
        Sheep {
            name: name,
            naked: false,
        }
    }

    fn name(&self) -> &'static str {
        self.name
    }
    // 这里要显示标注'static,如果不标注，默认和self的生命周期一样，编译器会报错
    fn noise(&self) -> &'static str {
        if self.is_naked() {
            "baaaaah?"
        } else {
            "baaaaah!"
        }
    }

    // 默认的特征方法可以被重写
    fn talk(&self) {
        // 例如，我们可以加入一些短暂的停顿与思考
        println!("{} pauses briefly... {}", self.name, self.noise());
    }
}

fn main() {
    // 在这种情况下，类型注解是必须的，因为 `Animal::new` 返回的 `Self` 可以是任何实现了 `Animal` 的类型
    let mut dolly: Sheep = Animal::new("Dolly");

    dolly.talk();
    dolly.shear();
    dolly.talk();
}

/* src/bin/01_traits_basics.rs

// 定义一个区块网络节点的底层结构体
struct BlockchainNode {
    id: u64,
    is_validator: bool,
}

// 定义 NodeController 特征
trait NodeController {
    // 关联函数签名；'Self' 指代实现该特征的具体类型
    fn new(id: u64, is_validator: bool) -> Self;

    // 实例方法签名
    fn node_id(&self) -> u64;
    fn role_name(&self) -> &str;

    // 带有默认实现的方法
    fn heartbeat(&self) {
        println!("Node [{}] ({}) is alive and syncing...", self.node_id(), self.role_name());
    }
}

// 为 BlockchainNode 实现 NodeController 特征
impl NodeController for BlockchainNode {
    fn new(id: u64, is_validator: bool) -> Self {
        Self { id, is_validator }
    }

    fn node_id(&self) -> u64 {
        self.id
    }

    fn role_name(&self) -> &str {
        if self.is_validator { "Validator" } else { "FullNode" }
    }

    // 显式重写（Override）默认的 heartbeat 方法
    fn heartbeat(&self) {
        println!(">> [Consensus Layer] Node ID: {}, Role: {} heartbeat acknowledged.", self.node_id(), self.role_name());
    }
}

fn main() {
    // 显式指定类型以调用关联函数 new
    let node: BlockchainNode = NodeController::new(42, true);
    
    // 调用重写后的方法
    node.heartbeat();
}
*/