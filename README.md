rust-by-example/               # 仓库根目录
├── Cargo.toml                 # Workspace 工作区配置
├── README.md                  # 你的总体学习总结与心得
├── 01_hello_world/            # 第1章 文件夹
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs            # 第1章 总入口/测试
│       └── bin/               # 小节独立代码练习（可通过 cargo run --bin 运行）
│           ├── 01_hello.rs    # 1. Hello World
│           ├── 02_comments.rs # 1.1 Comments
│           ├── 03_print.rs    # 1.2 Formatted print
│           ├── 04_debug.rs    # 1.2.1 Debug
│           ├── 05_display.rs  # 1.2.2 Display
│           ├── 06_list.rs     # 1.2.2.1 Testcase: List
│           └── 07_color.rs    # 1.2.3 Formatting
├── 02_primitives/             # 第2章 文件夹
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── ...（其他章节依次类推）



在 Rust 开发中，把这些基础工具和架构概念厘清，能让你后续写代码、做笔记时少走很多弯路。下面为你逐一拆解这些核心概念和日常开发命令：

---

### 一、 核心文件与 Workspace 的作用

#### 1. `Cargo.toml` 是什么？

`Cargo.toml` 是 Rust 项目的**元数据与配置文件**（类似于 Node.js 的 `package.json` 或 Python 的 `requirements.txt`）。

* **作用**：它告诉 Cargo 这个项目的名称、版本、Rust 版本（Edition）、用到的第三方依赖库（`dependencies`），以及项目有哪些可执行文件或库目标。

#### 2. Workspace（工作区）配置有什么作用？

当你的仓库变得很大，包含几千行代码或 24 个独立的学习章节时，如果每个章节都独立编译，会产生大量的 `target` 编译缓存，极度占用磁盘空间，且无法统一管理。

* **统一管理依赖**：在根目录配置 Workspace 后，所有子文件夹（`01_hello_world`, `02_primitives` 等）共享同一个 `Cargo.lock` 文件和同一个 `target/` 编译缓存目录，大幅节省 Mac 磁盘空间。
* **一键批量操作**：你可以在根目录下运行 `cargo check`，一行命令直接检查所有 24 个章节的代码语法，无需一个个文件夹进去检查。

---

### 二、 `src/` 目录下 `main.rs`、`lib.rs` 与 `bin/` 的分工

Rust 对 `src/` 目录下的文件名有着**约定俗成**的特殊含义，理解这些约定能让你清楚代码该放在哪：

| 文件 / 目录 | 角色类型 | 作用与适用场景 |
| --- | --- | --- |
| **`src/main.rs`** | **Binary 默认入口** | 项目的默认可执行文件入口（必须包含 `fn main()`）。运行 `cargo run` 时默认执行的就是它。 |
| **`src/lib.rs`** | **Library (库) 入口** | 用于编写**供其他代码调用的逻辑/函数**，不能直接运行，没有 `fn main()`。里面主要是 `pub fn` 或结构体定义。 |
| **`src/bin/*.rs`** | **多可执行文件目录** | **精读笔记的核心位置**。`bin` 是 *Binary* 的缩写。Rust 约定：放在 `src/bin/` 目录下的每一个 `.rs` 文件，都会被看作一个**独立的可执行程序**（每个文件里面都要写自己的 `fn main()`）。 |

> **为什么要放在 `bin/` 目录下？**
> 如果一个 Cargo 包（比如 `01_hello_world`）里只有 `main.rs`，你只能写一个 `fn main()`。但第一章有 7 个小节（Hello、Comments、Debug、Display...），如果全挤在一个 `main.rs` 里会非常杂乱。
> 放在 `bin/` 目录下后，你可以创建 `bin/01_hello.rs`、`bin/02_comments.rs`，它们彼此隔离、互不干涉，每个文件都能单独编译运行！

---

### 三、 Mac 终端日常命令速查（编译、检查、运行）

在 Mac 的终端（或者 VSCode 自带终端）里，你可以根据不同需求使用以下命令：

#### 1. 代码检查（极速，不生成可执行文件）

在写代码或做笔记时，**不要频繁使用 `cargo run`，建议优先使用检查命令**，速度快数倍：

* **`cargo check`**：快速检查当前项目（或整个 Workspace）是否有语法错误或类型错误。
* **`cargo clippy`**：Rust 官方的“代码诊断/进阶检查工具”（比 `cargo check` 更严厉）。它不仅检查错误，还会提示你写得不符合 Rust 惯用法的地方，并给出修改建议。

#### 2. 代码运行（Run）

##### 场景 A：运行整个包（Package）的默认入口

如果你在 `01_hello_world` 目录下，或者在根目录下想运行某章的 `main.rs`：

```bash
# 在根目录下指定包名运行
cargo run -p 01_hello_world

```

##### 场景 B：运行 `bin/` 目录下的单一文件（最常用！）

假设你想运行 `01_hello_world/src/bin/05_display.rs` 这个单文件：

```bash
# 格式：cargo run -p <包名> --bin <文件名(不带.rs后缀)>
cargo run -p 01_hello_world --bin 05_display

```

*如果你已经终端 `cd` 进入了 `01_hello_world` 目录，可以简写为：*

```bash
cargo run --bin 05_display

```

##### 场景 C：只编译不运行

如果你想生成最终的可执行二进制文件：

```bash
# 编译整个 Workspace
cargo build

# 只编译某个 bin 单一文件
cargo build -p 01_hello_world --bin 05_display

```

---

### 四、 总结：你的日常精读工作流

现在你可以按照这个极简高效的流程来刷书：

1. **新建文件**：读到第 1 章的 Display 小节，在 `01_hello_world/src/bin/` 下新建 `05_display.rs`。


2. **编写与总结**：在里面写 `fn main()`，敲入代码，并在上方用 `//` 写下自己的理解和笔记。
3. **实时检查**：写代码过程中，VSCode 的 `rust-analyzer` 会自动检查；或者在终端敲 `cargo clippy` 查看优化建议。
4. **单文件运行**：运行 `cargo run -p 01_hello_world --bin 05_display` 验证输出。