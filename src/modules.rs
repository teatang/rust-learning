// ========================================
// 10. 模块系统和包管理
// ========================================

// 模块系统允许代码组织成可重用的单元
// - 模块（module）：将相关功能分组
// - crate（ crates.io 上发布的包）
// - 包（package）：一个或多个 crate

/// 可见性修饰符：
/// - pub：公开
/// - pub(crate)：模块内可见
/// - pub(super)：父模块可见
/// - pub(in path)：指定路径可见

// 定义一个公开模块
pub mod my_module {
    // 私有函数（仅在模块内可见）
    fn private_function() {
        println!("私有函数");
    }

    // 公开函数
    pub fn public_function() {
        println!("公开函数");
        private_function();
    }

    // 嵌套模块
    pub mod nested {
        pub fn inner_function() {
            println!("内部函数");
        }
    }

    // 导出路径
    pub use nested::inner_function as run_inner;
}

// 重新导出
pub use std::collections::HashMap as MyHashMap;

/// 路径与 use
fn path_demo() {
    // 相对路径
    my_module::public_function();

    // 使用 use 导入
    use my_module::nested::inner_function;
    inner_function();

    // 使用重新导出的
    my_module::run_inner();
}

/// 演示 crate 级别
/// 在 Cargo.toml 中定义的包名就是 crate 名

/// 条件编译
#[cfg(test)]
mod config_demo {
    #[test]
    fn test_only_in_test() {
        assert_eq!(2 + 2, 4);
    }
}

// 特性（features）- 在 Cargo.toml 中定义
#[cfg(feature = "advanced")]
pub mod advanced_feature {
    pub fn advanced_function() {
        println!("高级功能");
    }
}

pub fn run_demo() {
    println!("--- 10. 模块系统和包管理 ---");

    path_demo();

    // 演示 use
    use crate::modules::MyHashMap;
    let mut map: MyHashMap<String, i32> = MyHashMap::new();
    map.insert("key".to_string(), 42);
    println!("HashMap 示例: {:?}", map);

    // 特性演示
    #[cfg(feature = "advanced")]
    advanced_feature::advanced_function();

    println!();
}

// ==================== 子模块文件方式 ====================
//
// Rust 支持两种模块定义方式：
// 1. 内联模块：直接在文件中定义 mod module_name { ... }
// 2. 文件模块：module_name.rs 或 module_name/mod.rs
//
// 目录结构示例：
// src/
//   main.rs
//   lib.rs
//   module/
//     mod.rs      (定义子模块)
//     submodule.rs
//
// Cargo.toml 中的 [lib] 和 [[bin]] 定义入口点

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_access() {
        my_module::public_function();
    }

    #[test]
    fn test_nested_module() {
        my_module::nested::inner_function();
    }

    #[test]
    fn test_re_exports() {
        my_module::run_inner();
    }

    #[test]
    fn test_hashmap_re_export() {
        let mut map: crate::modules::MyHashMap<String, i32> = crate::modules::MyHashMap::new();
        map.insert("test".to_string(), 1);
        assert_eq!(map.get("test"), Some(&1));
    }
}
