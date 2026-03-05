// ========================================
// 6. 引用与切片
// ========================================

/// 引用（References）允许在不获取所有权的情况下访问数据
/// 切片（Slices）是对数据部分内容的引用

/// 字符串切片
fn string_slice() {
    let s = String::from("hello world");

    // 整个字符串的引用
    let whole = &s[..];
    println!("整个字符串: {}", whole);

    // 部分切片
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("hello: {}, world: {}", hello, world);

    // 简写形式
    let hello = &s[..5];
    let world = &s[6..];
    println!("简写 - hello: {}, world: {}", hello, world);
}

/// 数组切片
fn array_slice() {
    let arr = [1, 2, 3, 4, 5];

    let slice: &[i32] = &arr[1..4];
    println!("数组切片 [1..4]: {:?}", slice);

    // 遍历切片
    for element in slice {
        println!("元素: {}", element);
    }
}

/// 函数参数中使用切片
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    &s
}

/// 引用作为函数参数
fn calculate_length(s: &String) -> usize {
    s.len()
}

/// 可变引用
fn modify_string(s: &mut String) {
    s.push_str(" (modified)");
}

pub fn run_demo() {
    println!("--- 6. 引用与切片 ---");

    string_slice();
    array_slice();

    let s = String::from("hello world");
    let word = first_word(&s);
    println!("第一个单词: {}", word);

    // 使用 &str 参数（更通用，可以接受 String 和 &str）
    let s2 = "another example";
    let word2 = first_word(s2);
    println!("第二个单词: {}", word2);

    // 引用长度
    let s3 = String::from("reference");
    let len = calculate_length(&s3);
    println!("字符串长度: {}", len);

    // 可变引用
    let mut s4 = String::from("mutable");
    modify_string(&mut s4);
    println!("修改后: {}", s4);

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_slice() {
        let s = String::from("hello");
        let hello = &s[0..5];
        assert_eq!(hello, "hello");
    }

    #[test]
    fn test_string_slice_shorthand() {
        let s = String::from("hello world");
        assert_eq!(&s[..5], "hello");
        assert_eq!(&s[6..], "world");
    }

    #[test]
    fn test_array_slice() {
        let arr = [1, 2, 3, 4, 5];
        let slice = &arr[1..4];
        assert_eq!(slice, &[2, 3, 4]);
    }

    #[test]
    fn test_first_word() {
        let s = "hello world";
        assert_eq!(first_word(s), "hello");
        assert_eq!(first_word("hi"), "hi");
    }

    #[test]
    fn test_first_word_string() {
        let s = String::from("hello world");
        assert_eq!(first_word(&s), "hello");
    }

    #[test]
    fn test_calculate_length() {
        let s = String::from("test");
        assert_eq!(calculate_length(&s), 4);
    }

    #[test]
    fn test_modify_string() {
        let mut s = String::from("hello");
        modify_string(&mut s);
        assert_eq!(s, "hello (modified)");
    }
}
