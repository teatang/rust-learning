// ========================================
// 2. 数据类型（标量与复合）
// ========================================

/// 标量类型：整数、浮点数、布尔值、字符
/// 复合类型：元组、数组

// 标量类型示例
fn scalar_types() {
    // 整数类型
    let decimal = 98_222;      // 十进制
    let hex = 0xff;           // 十六进制
    let octal = 0o77;         // 八进制
    let binary = 0b1111_0000; // 二进制
    let byte = b'A';          // 字节

    println!("整数示例: {}, {}, {}, {}, {}", decimal, hex, octal, binary, byte);

    // 浮点数
    let x = 2.0;              // f64
    let y: f32 = 3.0;         // f32
    println!("浮点数: x={}, y={}", x, y);

    // 布尔值
    let t = true;
    let f: bool = false;
    println!("布尔值: t={}, f={}", t, f);

    // 字符（Unicode 标量值）
    let c = 'z';
    let z = 'ℤ';
    let heart_eyed_cat = '😻';
    println!("字符: {}, {}, {}", c, z, heart_eyed_cat);
}

// 复合类型示例
fn compound_types() {
    // 元组 - 可以包含不同类型
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;  // 解构
    println!("元组: x={}, y={}, z={}", x, y, z);
    println!("元组第一个元素: {}", tup.0);

    // 数组 - 所有元素类型相同
    let arr = [1, 2, 3, 4, 5];
    let months: [&str; 12] = [
        "一月", "二月", "三月", "四月", "五月", "六月",
        "七月", "八月", "九月", "十月", "十一月", "十二月"
    ];

    println!("数组: {:?}", arr);
    println!("月份数组: {:?}", months);

    // 访问数组元素
    println!("数组第一个元素: {}", arr[0]);
}

pub fn run_demo() {
    println!("--- 2. 数据类型 ---");
    scalar_types();
    compound_types();
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integer_types() {
        let decimal = 42;
        let hex = 0x2A;
        let octal = 0o52;
        let binary = 0b101010;

        assert_eq!(decimal, 42);
        assert_eq!(hex, 42);
        assert_eq!(octal, 42);
        assert_eq!(binary, 42);
    }

    #[test]
    fn test_floating_point() {
        let x = 2.0;
        let y: f32 = 3.0;

        assert_eq!(x, 2.0);
        assert_eq!(y, 3.0);
    }

    #[test]
    fn test_boolean() {
        let t = true;
        assert!(t);
        assert!(!false);
    }

    #[test]
    fn test_tuple() {
        let tup = (500, 6.4, 1);
        assert_eq!(tup.0, 500);
        assert_eq!(tup.1, 6.4);
        assert_eq!(tup.2, 1);

        let (x, y, z) = tup;
        assert_eq!(x + y as i32 + z, 507);
    }

    #[test]
    fn test_array() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(arr.len(), 5);
        assert_eq!(arr[0], 1);
        assert_eq!(arr[4], 5);
    }

    #[test]
    fn test_array_access() {
        let arr = [10, 20, 30, 40, 50];
        assert_eq!(arr[2], 30);
    }
}
