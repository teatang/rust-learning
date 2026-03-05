# Rust 核心主题学习示例

一个全面的 Rust 语言学习项目，覆盖 Rust 核心概念和常用模式。

## 项目概述

本项目旨在通过实际代码示例帮助学习 Rust 语言，涵盖 16 个核心主题：

1. **变量和可变性** - 变量绑定、可变性、常量、变量遮蔽
2. **数据类型** - 标量类型（整数、浮点、布尔、字符）和复合类型（元组、数组）
3. **函数与作用域** - 函数定义、闭包、作用域规则
4. **流程控制** - if/else、loop、while、for、match
5. **所有权与借用** - 所有权规则、借用规则、生命周期
6. **引用与切片** - 不可变引用、可变引用、字符串切片、数组切片
7. **结构体和方法** - 结构体定义、方法、关联函数、元组结构体
8. **枚举与模式匹配** - 枚举定义、Option、match 表达式、if let
9. **集合类型** - Vec、String、HashMap、HashSet、VecDeque
10. **模块系统** - 模块定义、可见性、use、pub、crate
11. **错误处理** - Result、Option、? 运算符、自定义错误类型
12. **泛型** - 泛型函数、泛型结构体、泛型方法、trait bound
13. **Trait 与 Trait Bound** - trait 定义、trait 实现、默认实现、条件实现
14. **生命周期** - 生命周期标注、'static、泛型与生命周期
15. **标准库与宏** - 常用宏（println!, vec!, assert!）、迭代器、Option/Result 方法
16. **异步编程** - async/await、tokio 运行时、并发执行、Stream

## 快速开始

### 环境要求

- Rust 1.70+
- Cargo（随 Rust 一起安装）

### 构建项目

```bash
# Debug 构建
cargo build

# Release 构建
cargo build --release

# 运行
cargo run
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test variables

# 查看测试覆盖
cargo test --lib
```

### 代码质量工具

```bash
# 代码格式化
cargo fmt

# 代码检查
cargo clippy
```

## 项目结构

```
rust-learning/
├── src/
│   ├── main.rs              # 主入口
│   ├── variables.rs         # 变量和可变性
│   ├── data_types.rs        # 数据类型
│   ├── functions.rs         # 函数与作用域
│   ├── control_flow.rs      # 流程控制
│   ├── ownership.rs         # 所有权与借用
│   ├── references.rs        # 引用与切片
│   ├── structs.rs           # 结构体和方法
│   ├── enums.rs             # 枚举与模式匹配
│   ├── collections.rs        # 集合类型
│   ├── modules.rs           # 模块系统
│   ├── error_handling.rs    # 错误处理
│   ├── generics.rs          # 泛型
│   ├── traits.rs            # Trait 与 Trait Bound
│   ├── lifetimes.rs         # 生命周期
│   ├── stdlib.rs            # 标准库与宏
│   └── async_demo.rs        # 异步编程
├── Cargo.toml               # 项目配置
├── CLAUDE.md                # Claude Code 指导文件
└── README.md                # 本文件
```

## 学习建议

1. **按顺序学习**：建议按模块编号顺序学习每个主题
2. **运行示例**：每个模块都有 `run_demo` 函数，可以在运行程序时看到输出
3. **阅读测试**：每个模块都有单元测试，通过测试可以更好地理解功能
4. **动手实践**：尝试修改代码，运行测试，观察结果

## 依赖项

- `tokio` - 异步运行时
- `thiserror` - 错误处理
- `anyhow` - 错误处理
- `itertools` - 迭代器工具

## 许可证

MIT License，详见 [LICENSE](LICENSE) 文件

MIT License
