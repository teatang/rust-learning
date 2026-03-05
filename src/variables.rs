// ========================================
// 1. 变量和可变性
// ========================================

/// 变量默认是不可变的（immutable）
/// 使用 mut 关键字使变量可变
pub fn run_demo() {
    println!("--- 1. 变量和可变性 ---");

    // 不可变变量
    let x = 5;
    println!("不可变变量 x = {}", x);

    // 可变变量
    let mut y = 10;
    println!("可变变量 y = {}", y);
    y = 20;
    println!("修改后 y = {}", y);

    // 常量（必须标注类型）
    const MAX_SIZE: u32 = 100;
    println!("常量 MAX_SIZE = {}", MAX_SIZE);

    // 变量遮蔽（shadowing）
    let z = 5;
    let z = z + 1;  // 遮蔽前一个 z
    let z = z * 2;  // 再次遮蔽
    println!("遮蔽后的 z = {}", z);

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_variable() {
        let x = 5;
        assert_eq!(x, 5);
    }

    #[test]
    fn test_mutable_variable() {
        let mut y = 10;
        y = 20;
        assert_eq!(y, 20);
    }

    #[test]
    fn test_constant() {
        const MAX_SIZE: u32 = 100;
        assert_eq!(MAX_SIZE, 100);
    }

    #[test]
    fn test_shadowing() {
        let z = 5;
        let z = z + 1;
        let z = z * 2;
        assert_eq!(z, 12);
    }
}
