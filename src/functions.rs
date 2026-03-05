// ========================================
// 3. 函数与作用域
// ========================================

// 函数定义
// Rust 使用 snake_case 命名风格

/// 简单的加法函数
fn add(a: i32, b: i32) -> i32 {
    a + b  // 隐式返回值（无分号）
}

/// 使用 return 关键字显式返回
fn add_with_return(a: i32, b: i32) -> i32 {
    return a + b;
}

/// 没有返回值的函数 -> 返回单元类型 ()
fn print_sum(a: i32, b: i32) {
    println!("{} + {} = {}", a, b, a + b);
}

/// 演示作用域和变量遮蔽
fn demonstrate_scope() {
    let x = 5;

    // 内部代码块作用域
    {
        let y = 10;
        println!("内部作用域: x = {}, y = {}", x, y);
    }

    // y 在这里不可用
    println!("外部作用域: x = {}", x);

    // 变量遮蔽（在内部作用域中）
    let x = x + 1;
    println!("遮蔽后: x = {}", x);
}

/// 演示闭包（函数作为返回值）
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

pub fn run_demo() {
    println!("--- 3. 函数与作用域 ---");

    let result = add(5, 3);
    println!("add(5, 3) = {}", result);

    print_sum(10, 20);

    demonstrate_scope();

    // 使用闭包
    let add_5 = make_adder(5);
    println!("闭包 add_5(10) = {}", add_5(10));

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
        assert_eq!(add(0, 0), 0);
    }

    #[test]
    fn test_add_with_return() {
        assert_eq!(add_with_return(10, 20), 30);
    }

    #[test]
    fn test_make_adder() {
        let add_10 = make_adder(10);
        assert_eq!(add_10(5), 15);
        assert_eq!(add_10(-5), 5);

        let add_100 = make_adder(100);
        assert_eq!(add_100(50), 150);
    }

    #[test]
    fn test_scope() {
        let x = 5;
        {
            let y = 10;
            assert_eq!(x + y, 15);
        }
        // y 在这里不可用，只测试 x
        assert_eq!(x, 5);
    }
}
