// Rust 核心主题学习示例
// 该项目涵盖了 Rust 语言的核心概念和常用模式

mod variables;      // 1. 变量和可变性
mod data_types;    // 2. 数据类型（标量与复合）
mod functions;      // 3. 函数与作用域
mod control_flow;  // 4. 流程控制
mod ownership;      // 5. 所有权与借用
mod references;     // 6. 引用与切片
mod structs;       // 7. 结构体和方法
mod enums;         // 8. 枚举与模式匹配
mod collections;   // 9. 常见集合类型
mod modules;       // 10. 模块系统和包管理
mod error_handling; // 11. 错误处理
mod generics;      // 12. 泛型
mod traits;        // 13. Trait 与 Trait Bound
mod lifetimes;     // 14. 生命周期
mod stdlib;        // 15. 常用标准库函数与实用宏
mod async_demo;    // 16. 异步编程

fn main() {
    println!("=== Rust 核心主题学习示例 ===\n");

    // 运行各模块的演示
    variables::run_demo();
    data_types::run_demo();
    functions::run_demo();
    control_flow::run_demo();
    ownership::run_demo();
    references::run_demo();
    structs::run_demo();
    enums::run_demo();
    collections::run_demo();
    modules::run_demo();
    error_handling::run_demo();
    generics::run_demo();
    traits::run_demo();
    lifetimes::run_demo();
    stdlib::run_demo();
    async_demo::run_demo();

    println!("\n=== 所有演示完成 ===");
}
