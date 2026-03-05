// ========================================
// 12. 泛型（generics）
// ========================================

use std::cmp::PartialOrd;
use std::fmt;

/// 泛型函数 - 最大值
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

/// 泛型结构体
#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn new(x: T, y: U) -> Self {
        Point { x, y }
    }

    // 泛型方法的mixup
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

/// 泛型枚举
enum Result<T, E> {
    Ok(T),
    Err(E),
}

/// 泛型方法
impl<T, U> Point<T, U> {
    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &U {
        &self.y
    }
}

// 为特定类型实现方法
impl Point<f64, f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

/// trait 约束的泛型
fn notify<T: crate::traits::Summary>(item: &T) {
    println!("通知: {}", item.summarize());
}

// 使用 impl Trait 语法（更简洁）
fn notify_impl(item: &impl crate::traits::Summary) {
    println!("通知: {}", item.summarize());
}

// 使用 trait bound
fn some_function<T: fmt::Display + Clone, U: Clone + fmt::Display>(t: T, u: U) -> String {
    format!("t: {}, u: {}", t, u)
}

// 使用 where 子句
fn other_function<T, U>(t: T, u: U) -> String
where
    T: fmt::Display + Clone,
    U: fmt::Display + Clone,
{
    format!("t: {}, u: {}", t, u)
}

pub fn run_demo() {
    println!("--- 12. 泛型 ---");

    // 使用泛型函数
    let numbers = vec![34, 50, 25, 100, 65];
    let result = largest(&numbers);
    println!("最大值: {}", result);

    let chars = vec!['y', 'm', 'a', 'q'];
    let result = largest(&chars);
    println!("最大字符: {}", result);

    // 使用泛型结构体
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 5.0, y: 10.0 };
    println!("p1: {:?}", p1);
    println!("p2: {:?}", p2);

    let p3 = Point::new(5, 4.0);
    println!("p3: {:?}", p3);

    // mixup 方法
    let p4 = p1.mixup(p2);
    println!("p4 mixup: {:?}", p4);

    // 特定类型方法
    let p5 = Point { x: 3.0, y: 4.0 };
    println!("距离原点: {}", p5.distance_from_origin());

    // trait bound
    let t = "hello";
    let u = "world";
    println!("some_function: {}", some_function(t, u));

    // where 子句
    println!("other_function: {}", other_function(t, u));

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest_i32() {
        let numbers = vec![34, 50, 25, 100, 65];
        assert_eq!(*largest(&numbers), 100);
    }

    #[test]
    fn test_largest_char() {
        let chars = vec!['y', 'm', 'a', 'q'];
        assert_eq!(*largest(&chars), 'y');
    }

    #[test]
    fn test_point_new() {
        let p = Point::new(5, 10);
        assert_eq!(*p.x(), 5);
        assert_eq!(*p.y(), 10);
    }

    #[test]
    fn test_point_mixup() {
        let p1 = Point { x: 5, y: 10.0 };
        let p2 = Point { x: "hello", y: 'c' };
        let p3 = p1.mixup(p2);
        assert_eq!(*p3.x(), 5);
        assert_eq!(*p3.y(), 'c');
    }

    #[test]
    fn test_point_distance() {
        let p = Point { x: 3.0, y: 4.0 };
        assert_eq!(p.distance_from_origin(), 5.0);
    }

    #[test]
    fn test_generic_enum() {
        let ok: Result<i32, &str> = Result::Ok(5);
        let err: Result<i32, &str> = Result::Err("error");

        assert!(matches!(ok, Result::Ok(5)));
        assert!(matches!(err, Result::Err("error")));
    }
}
