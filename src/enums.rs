// ========================================
// 8. 枚举与模式匹配
// ========================================

use std::fmt;

/// 基础枚举
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

/// 带数据的枚举
#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit 消息"),
            Message::Move { x, y } => println!("Move 到 ({}, {})", x, y),
            Message::Write(text) => println!("Write: {}", text),
            Message::ChangeColor(r, g, b) => println!("ChangeColor: RGB({}, {}, {})", r, g, b),
        }
    }
}

/// Option 枚举（标准库中的）
/// enum Option<T> { Some(T), None }

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

/// if let 简化匹配
fn if_let_example() {
    let some_u8_value = Some(3u8);

    // 使用 match
    match some_u8_value {
        Some(3) => println!("three"),
        _ => println!("other"),
    }

    // 使用 if let（更简洁）
    if let Some(3) = some_u8_value {
        println!("three!");
    }
}

/// 枚举实现 trait
#[derive(Debug)]
enum Status {
    Rich,
    Poor,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Rich => write!(f, "rich"),
            Status::Poor => write!(f, "poor"),
        }
    }
}

pub fn run_demo() {
    println!("--- 8. 枚举与模式匹配 ---");

    // 基础枚举
    let dir = Direction::North;
    match dir {
        Direction::North => println!("向北"),
        Direction::South => println!("向南"),
        Direction::East => println!("向东"),
        Direction::West => println!("向西"),
    }

    // 带数据的枚举
    let messages = vec![
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 128, 0),
    ];

    for msg in messages {
        msg.call();
    }

    // Option 类型
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    println!("five: {:?}, six: {:?}, none: {:?}", five, six, none);

    // if let
    if_let_example();

    // 枚举 Display
    let status = Status::Rich;
    println!("Status: {}", status);

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direction() {
        let dir = Direction::North;
        assert_eq!(dir, Direction::North);
        assert_ne!(dir, Direction::South);
    }

    #[test]
    fn test_message_move() {
        let msg = Message::Move { x: 10, y: 20 };
        if let Message::Move { x, y } = msg {
            assert_eq!(x, 10);
            assert_eq!(y, 20);
        }
    }

    #[test]
    fn test_message_write() {
        let msg = Message::Write(String::from("test"));
        if let Message::Write(s) = msg {
            assert_eq!(s, "test");
        }
    }

    #[test]
    fn test_plus_one() {
        assert_eq!(plus_one(Some(5)), Some(6));
        assert_eq!(plus_one(None), None);
    }

    #[test]
    fn test_status_display() {
        assert_eq!(format!("{}", Status::Rich), "rich");
        assert_eq!(format!("{}", Status::Poor), "poor");
    }

    #[test]
    fn test_option_some() {
        let x: Option<i32> = Some(2);
        assert!(x.is_some());
        assert_eq!(x.unwrap(), 2);
    }

    #[test]
    fn test_option_none() {
        let x: Option<i32> = None;
        assert!(x.is_none());
    }
}
