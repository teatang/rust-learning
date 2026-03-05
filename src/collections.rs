// ========================================
// 9. 常见集合类型及常用操作
// ========================================

use std::collections::{HashMap, HashSet, VecDeque};

/// 动态数组 Vec
fn vec_demo() {
    // 创建 Vec
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // 使用 vec! 宏创建
    let v2 = vec![1, 2, 3, 4, 5];

    // 访问元素
    println!("v[0] = {}", v[0]);
    println!("v2.get(2) = {:?}", v2.get(2));

    // 遍历
    for i in &v {
        print!("{} ", i);
    }
    println!();

    // 修改
    v.push(4);
    v.push(5);

    // 移除元素
    let last = v.pop();
    println!("移除最后一个元素: {:?}", last);

    // 使用枚举存储混合类型（通过 Box）
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    println!("混合类型 Vec: {:?}", row);
}

/// 字符串
fn string_demo() {
    // 字符串字面量（&str）
    let s1: &str = "hello";

    // String（堆分配的可变字符串）
    let mut s2 = String::from("hello");
    s2.push_str(", world");
    s2.push('!');

    println!("s1: {}", s1);
    println!("s2: {}", s2);

    // 字符串连接
    let s3 = String::from("Hello, ");
    let s4 = String::from("world!");
    let s5 = s3 + &s4;
    // println!("{}", s3);  // s3 已被移动
    println!("s5: {}", s5);

    // format! 宏
    let s6 = format!("{}-{}", s4, s5);
    println!("format: {}", s6);

    // 字符串索引（需要小心）
    let hello = "Здравствуйте";
    let s = &hello[0..4];  // 获取前4个字节
    println!("前4个字节: {}", s);

    // 字符遍历
    for c in "नमस्ते".chars() {
        print!("{} ", c);
    }
    println!();

    // 字节遍历
    for b in "hello".bytes() {
        print!("{} ", b);
    }
    println!();
}

/// HashMap
fn hashmap_demo() {
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    // 插入
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // 访问
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    println!("Blue 得分: {:?}", score);

    // 遍历
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // 更新
    scores.insert(String::from("Blue"), 25);
    println!("更新后 Blue: {:?}", scores.get("Blue"));

    // or_insert（键不存在时插入）
    scores.entry(String::from("Green")).or_insert(30);
    println!("Green: {:?}", scores.get("Green"));

    // 根据旧值更新
    let text = "hello world wonderful world";
    let mut word_count = HashMap::new();

    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1;
    }
    println!("词频统计: {:?}", word_count);
}

/// HashSet
fn hashset_demo() {
    let mut books = HashSet::new();

    books.insert("The Rust Programming Language");
    books.insert("Programming Rust");
    books.insert("Rust in Action");

    println!("书籍数量: {}", books.len());

    if books.contains("The Rust Programming Language") {
        println!("包含 Rust 编程语言");
    }

    books.remove("Programming Rust");

    let other_books: HashSet<&str> = [
        "Zero To Production In Rust",
        "The Rust Programming Language",
    ].iter().cloned().collect();

    let intersection: Vec<_> = books.intersection(&other_books).collect();
    println!("交集: {:?}", intersection);
}

/// VecDeque（双端队列）
fn vecdeque_demo() {
    let mut queue = VecDeque::new();

    queue.push_back(1);
    queue.push_back(2);
    queue.push_front(0);

    println!("队列: {:?}", queue);

    let front = queue.pop_front();
    println!("弹出前端: {:?}", front);
    println!("剩余: {:?}", queue);

    let back = queue.pop_back();
    println!("弹出后端: {:?}", back);
}

pub fn run_demo() {
    println!("--- 9. 常见集合类型 ---");

    vec_demo();
    string_demo();
    hashmap_demo();
    hashset_demo();
    vecdeque_demo();

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(v.len(), 5);
        assert_eq!(v[0], 1);
        assert_eq!(v.last(), Some(&5));
    }

    #[test]
    fn test_vec_push_pop() {
        let mut v = vec![1, 2];
        v.push(3);
        assert_eq!(v.pop(), Some(3));
        assert_eq!(v.pop(), Some(2));
    }

    #[test]
    fn test_string() {
        let s = String::from("hello");
        assert_eq!(s.len(), 5);
        assert!(s.contains("ell"));
        assert_eq!(s.replace("ell", "ip"), "hipo");
    }

    #[test]
    fn test_string_concatenation() {
        let s1 = String::from("Hello, ");
        let s2 = String::from("world!");
        let s3 = s1 + &s2;
        assert_eq!(s3, "Hello, world!");
    }

    #[test]
    fn test_hashmap() {
        let mut map = HashMap::new();
        map.insert("key1", 10);
        map.insert("key2", 20);

        assert_eq!(map.get("key1"), Some(&10));
        assert_eq!(map.len(), 2);

        map.remove("key1");
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn test_hashmap_or_insert() {
        let mut map = HashMap::new();
        map.entry("key").or_insert(10);
        map.entry("key").or_insert(20);
        assert_eq!(map.get("key"), Some(&10));
    }

    #[test]
    fn test_hashset() {
        let mut set = HashSet::new();
        set.insert(1);
        set.insert(2);
        set.insert(1);  // 重复

        assert_eq!(set.len(), 2);
        assert!(set.contains(&1));
        assert!(!set.contains(&3));
    }

    #[test]
    fn test_vecdeque() {
        let mut deque = VecDeque::new();
        deque.push_back(1);
        deque.push_back(2);
        deque.push_front(0);

        assert_eq!(deque.pop_front(), Some(0));
        assert_eq!(deque.pop_back(), Some(2));
    }
}
