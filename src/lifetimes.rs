// ========================================
// 14. 生命周期（lifetimes）
// ========================================

use std::fmt;

/// 生命周期确保引用始终有效
/// 语法: 'a, 'b, 'static 等

/// 基础示例 - 返回较长寿期的引用
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// 单个生命周期参数
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

/// 结构体中的生命周期
#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn announce_and_return(&self, announcement: &str) -> &str {
        println!("公告: {}", announcement);
        self.part
    }
}

/// 方法中的生命周期
impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    // 多个生命周期 - 第三个参数必须比 self 活得更久
    fn announce_and_return_part<'b>(&self, announcement: &'b str) -> &'b str {
        println!("注意: {}", announcement);
        announcement
    }
}

/// 静态生命周期 - 整个程序期间都有效
/// 字符串字面量默认是 'static
static GREETING: &str = "Hello";

fn static_lifetime() {
    let s: &'static str = "我有静态生命周期";
    println!("{}", s);
}

/// 生命周期省略规则
/// 1. 每个引用参数都有自己的生命周期
/// 2. 如果只有一个输入生命周期，则赋给所有输出生命周期
/// 3. 如果有 &self 或 &mut self，则生命周期赋给 self

/// 泛型、trait bound 和生命周期
fn longest_with_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: fmt::Display,
{
    println!("公告: {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// 组合多个生命周期
fn foo<'a, 'b>(x: &'a str, y: &'b str) -> &'b str {
    y  // 返回 y，所以返回类型必须与 'b 绑定
}

/// 早期绑定和后期绑定
struct Owner(i32);

impl Owner {
    // 编译器会推断出生命周期参数
    fn add_one(&mut self) {
        self.0 += 1;
    }

    fn print_and_id(&self) {
        println!("值为: {}", self.0);
    }
}

pub fn run_demo() {
    println!("--- 14. 生命周期 ---");

    // 基础示例
    let string1 = String::from("hello");
    let string2 = String::from("world!");
    let result = longest(&string1, &string2);
    println!("最长的字符串: {}", result);

    // 结构体中的生命周期
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("引用部分: {}", excerpt.part);
    println!("层级: {}", excerpt.level());

    // 方法调用
    println!("返回: {}", excerpt.announce_and_return("公告"));

    // 静态生命周期
    static_lifetime();

    // 泛型 + trait bound + 生命周期
    let s1 = "hello";
    let s2 = "world!";
    println!("最长带公告: {}", longest_with_announcement(s1, s2, "今天"));

    // 组合多个生命周期
    let result = foo("hello", "world");
    println!("foo 结果: {}", result);

    // Owner 示例
    let mut owner = Owner(18);
    owner.add_one();
    owner.print_and_id();

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        let s1 = "hello";
        let s2 = "world!";
        assert_eq!(longest(s1, s2), "world!");

        let s3 = "longer string";
        let s4 = "short";
        assert_eq!(longest(s3, s4), "longer string");
    }

    #[test]
    fn test_first_word() {
        let s = "hello world";
        assert_eq!(first_word(s), "hello");

        let s2 = "hello";
        assert_eq!(first_word(s2), "hello");
    }

    #[test]
    fn test_important_excerpt() {
        let novel = String::from("Call me Ishmael.");
        let excerpt = ImportantExcerpt {
            part: novel.split('.').next().unwrap(),
        };
        assert_eq!(excerpt.part, "Call me Ishmael");
    }

    #[test]
    fn test_announce_and_return() {
        let novel = String::from("Call me Ishmael. Some years ago...");
        let excerpt = ImportantExcerpt {
            part: novel.split('.').next().unwrap(),
        };
        let result = excerpt.announce_and_return("test announcement");
        assert_eq!(result, "Call me Ishmael");
    }

    #[test]
    fn test_longest_with_announcement() {
        let s1 = "hello";
        let s2 = "world";
        let result = longest_with_announcement(s1, s2, "test");
        assert_eq!(result, "world");
    }

    #[test]
    fn test_owner() {
        let mut owner = Owner(10);
        assert_eq!(owner.0, 10);
        owner.add_one();
        assert_eq!(owner.0, 11);
    }
}
