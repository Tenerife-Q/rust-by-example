// ch19_std_library_types/src/bin/03_strings.rs

fn main() {
    // (所有的类型标注都不是必需的，此处为了清晰教学而保留)

    // ==========================================
    // 1. 静态只读字符串切片 (&'static str)
    // ==========================================
    // 【底层慢动作解密】：
    // 该字符串被直接硬编码在二进制程序的只读数据段（.rodata）。
    // pangram 是一个 16 字节的胖指针：指向 .rodata 段的地址 + 字节长度 43。
    let pangram: &'static str = "the quick brown fox jumps over the lazy dog";
    println!("Pangram: {}", pangram);

    // ==========================================
    // 2. 零分配迭代器分词 (Zero-allocation Tokenization)
    // ==========================================
    println!("Words in reverse");
    // 【微观机制】：
    // 1. `split_whitespace()` 返回一个分词迭代器，每次迭代产生的 `word` 都是一个 `&str`
    //    （直接指向 `pangram` 对应词语切片的胖指针，全程零堆内存分配！）。
    // 2. `.rev()` 包装一个反向迭代器（DoubleEndedIterator），实现逆序输出。
    for word in pangram.split_whitespace().rev() {
        println!("> {}", word);
    }

    // ==========================================
    // 3. 收集字符并去重排序 (Chars to Vector)
    // ==========================================
    // 【底层微观慢动作】：
    // 1. `chars()` 遍历 UTF-8 字节并将其逐个解码为 32-bit (4字节) 的 Unicode 标量值 `char`。
    // 2. `.collect()` 将这些独立的 4 字节 `char` 收集进堆上分配的 `Vec<char>` 中。
    let mut chars: Vec<char> = pangram.chars().collect();
    
    // 原地对字符进行 Unicode 码点排序
    chars.sort();
    
    // 【dedup 原理】：移除连续的重复项（因此必须先 sort 才能彻底去重）。
    // 该操作直接在 Vec 的连续内存中通过双指针移动数据，时间复杂度 O(N)。
    chars.dedup();

    // ==========================================
    // 4. 构建动态可变堆字符串 (Growable String)
    // ==========================================
    // 在堆上申请一个初始容量为 0 的可变字符串（栈上仅占 24 字节）
    let mut string = String::new();
    for c in chars {
        // `push(char)`: 将单个 4 字节的 Unicode 字符编码为 1~4 个 UTF-8 字节并追加到末尾。
        string.push(c);
        
        // `push_str(&str)`: 追加一个现成的 UTF-8 字节切片。
        string.push_str(", ");
    }
    println!("Unique sorted characters: {}", string);

    // ==========================================
    // 5. 零拷贝裁剪切片 (Slice Trimming)
    // ==========================================
    // 指定需要被剔除的模式字符集
    let chars_to_trim: &[char] = &[' ', ','];
    
    // 【底层慢动作解密】：
    // `trim_matches` 并不会在堆上创建一份新的裁剪后字符串！
    // 它从两端移动指针和长度，返回一个直接借用自 `string` 的 `&str` 切片。
    // 栈上只是多了一个 16 字节的胖指针，内存开销为 0。
    let trimmed_str: &str = string.trim_matches(chars_to_trim);
    println!("Used characters: {}", trimmed_str);
    // 只会剔除两端的空格和逗号，中间的空格和逗号不会被剔除。

    // ==========================================
    // 6. 堆字符串替换 (Heap String Replacement)
    // ==========================================
    // 从只读字面量深拷贝数据并在堆上分配一块新的 UTF-8 内存
    let alice = String::from("I like dogs");
    
    // 【底层内存分配分析】：
    // `.replace()` 无法直接在原空间进行原地修改（因为替换前后长度可能变化），
    // 所以它会在堆上重新开辟一块空间，写入替换后的内容并返回全新的 `String`。
    let bob: String = alice.replace("dog", "cat");
    
    println!("Alice says: {}", alice);
    println!("Bob says: {}", bob);

} // <-- 离开作用域：
  // 1. `bob` 与 `alice` 的堆内存被释放。
  // 2. `string` 的堆内存被释放（注意：只要 `trimmed_str` 生命周期在此之前结束即可安全释放）。
  // 3. `chars`（Vec<char>）的堆内存被释放。