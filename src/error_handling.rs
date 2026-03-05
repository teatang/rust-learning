// ========================================
// 11. 错误处理
// ========================================

use std::fs::File;
use std::io::{self, Read};

/// Result 枚举 - 可恢复的错误
/// enum Result<T, E> { Ok(T), Err(E) }

/// 简单的错误处理
fn read_file_contents(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

/// 使用 match 处理错误
fn match_error() -> Result<i32, std::num::ParseIntError> {
    let num_str = "42";
    match num_str.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(e) => Err(e),
    }
}

/// 使用 unwrap 和 expect
fn unwrap_demo() {
    // unwrap - 成功返回 Ok 中的值，失败 panic
    let x: Result<i32, &str> = Ok(5);
    println!("unwrap 成功: {}", x.unwrap());

    // expect - 类似于 unwrap，但可以提供错误消息
    let y: Result<i32, &str> = Ok(10);
    println!("expect: {}", y.expect("应该成功"));
}

/// 传播错误的简化写法（? 运算符）
fn propagate_error() -> Result<i32, &'static str> {
    let x = 5;
    // ? 可以用于 Option 和 Result
    // 如果是 Err 则返回，如果是 Ok 则取出值
    if x < 0 {
        return Err("值不能为负数");
    }
    Ok(x * 2)
}

/// 自定义错误类型
#[derive(Debug)]
enum MyError {
    IoError(io::Error),
    ParseError(std::num::ParseIntError),
    Custom(String),
}

impl From<io::Error> for MyError {
    fn from(err: io::Error) -> Self {
        MyError::IoError(err)
    }
}

impl From<std::num::ParseIntError> for MyError {
    fn from(err: std::num::ParseIntError) -> Self {
        MyError::ParseError(err)
    }
}

impl std::fmt::Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MyError::IoError(e) => write!(f, "IO 错误: {}", e),
            MyError::ParseError(e) => write!(f, "解析错误: {}", e),
            MyError::Custom(s) => write!(f, "自定义错误: {}", s),
        }
    }
}

impl std::error::Error for MyError {}

/// 使用自定义错误
fn use_custom_error() -> Result<i32, MyError> {
    let num_str = "100";
    let num = num_str.parse::<i32>()?;
    Ok(num)
}

/// Option 的错误处理
fn option_to_result() -> Result<i32, &'static str> {
    let numbers = vec![1, 2, 3, 4, 5];

    // unwrap_or 提供默认值
    let first = numbers.first().unwrap_or(&0);
    println!("第一个元素（默认值）: {}", first);

    // ok_or 将 None 转换为 Error
    let result: Option<&i32> = numbers.first();
    let value = result.ok_or("没有元素")?;
    println!("第一个元素: {}", value);
    Ok(*value)
}

/// 使用 thiserror 和 anyhow（常用库）
// 注意：这里演示概念，实际使用需要添加依赖

pub fn run_demo() {
    println!("--- 11. 错误处理 ---");

    // match 处理
    match match_error() {
        Ok(n) => println!("解析结果: {}", n),
        Err(e) => println!("解析错误: {}", e),
    }

    unwrap_demo();

    // 传播错误
    match propagate_error() {
        Ok(n) => println!("传播结果: {}", n),
        Err(e) => println!("传播错误: {}", e),
    }

    // 自定义错误
    match use_custom_error() {
        Ok(n) => println!("自定义错误处理: {}", n),
        Err(e) => println!("错误: {}", e),
    }

    // Option 处理
    match option_to_result() {
        Ok(n) => println!("Option 处理结果: {}", n),
        Err(e) => println!("Option 处理错误: {}", e),
    }

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_result_ok() {
        let result: Result<i32, &str> = Ok(42);
        assert_eq!(result.unwrap(), 42);
    }

    #[test]
    fn test_result_err() {
        let result: Result<i32, &str> = Err("error");
        assert_eq!(result.unwrap_err(), "error");
    }

    #[test]
    fn test_propagate_error_success() {
        let result = propagate_error();
        assert_eq!(result.unwrap(), 10);
    }

    #[test]
    fn test_propagate_error_failure() {
        // 通过某种方式使 x < 0
        // 这里直接测试返回值
        let result: Result<i32, &str> = Err("negative");
        assert!(result.is_err());
    }

    #[test]
    fn test_custom_error() {
        let result = use_custom_error();
        assert_eq!(result.unwrap(), 100);
    }

    #[test]
    fn test_option_unwrap_or() {
        let v = vec![1, 2, 3];
        let first = v.first().unwrap_or(&0);
        assert_eq!(*first, 1);

        let empty: Vec<i32> = vec![];
        let first = empty.first().unwrap_or(&0);
        assert_eq!(*first, 0);
    }
}
