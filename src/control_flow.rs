// ========================================
// 4. 流程控制
// ========================================

/// if 表达式
fn if_expression() {
    let number = 6;

    if number % 4 == 0 {
        println!("数字能被 4 整除");
    } else if number % 3 == 0 {
        println!("数字能被 3 整除");
    } else if number % 2 == 0 {
        println!("数字能被 2 整除");
    } else {
        println!("数字不能被 2、3、4 整除");
    }

    // if 作为表达式（必须每个分支返回相同类型）
    let condition = true;
    let value = if condition { 5 } else { 6 };
    println!("if 表达式结果: {}", value);
}

/// loop 循环
fn loop_example() {
    let mut counter = 0;

    // loop 返回值
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;  // 返回值
        }
    };
    println!("loop 结果: {}", result);

    // 嵌套循环与标签
    let mut count = 0;
    'outer: loop {
        'inner: loop {
            count += 1;
            if count == 2 {
                break 'inner;  // 只跳出内层循环
            }
            if count == 5 {
                break 'outer;  // 跳出外层循环
            }
        }
    }
    println!("嵌套循环后 count = {}", count);
}

/// while 循环
fn while_example() {
    let mut number = 3;

    while number != 0 {
        println!("倒计时: {}", number);
        number -= 1;
    }
    println!("发射！");

    // 遍历数组
    let arr = [10, 20, 30, 40, 50];
    let mut index = 0;
    while index < arr.len() {
        println!("arr[{}] = {}", index, arr[index]);
        index += 1;
    }
}

/// for 循环（最常用）
fn for_example() {
    let arr = [10, 20, 30, 40, 50];

    // 遍历数组
    for element in arr {
        println!("元素: {}", element);
    }

    // 使用范围
    for number in (1..4).rev() {
        println!("{}!", number);
    }
    println!("起飞！");

    // 遍历向量
    let vector = vec![1, 2, 3, 4, 5];
    for (index, value) in vector.iter().enumerate() {
        println!("索引 {} = {}", index, value);
    }
}

/// match 匹配（强大的模式匹配）
fn match_example() {
    let coin = Coin::Penny;

    let value = match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    };
    println!("硬币价值: {} 分", value);

    // 带逻辑的 match
    let value_with_bonus = match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => {
            println!("25 分硬币！");
            25
        }
    };
    println!("带逻辑匹配: {}", value_with_bonus);
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

pub fn run_demo() {
    println!("--- 4. 流程控制 ---");

    if_expression();
    loop_example();
    while_example();
    for_example();
    match_example();

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_if_expression() {
        let condition = true;
        let result = if condition { 1 } else { 0 };
        assert_eq!(result, 1);

        let result2 = if !condition { 1 } else { 0 };
        assert_eq!(result2, 0);
    }

    #[test]
    fn test_loop_return() {
        let result = loop {
            break 42;
        };
        assert_eq!(result, 42);
    }

    #[test]
    fn test_nested_loop_label() {
        let mut count = 0;
        'outer: loop {
            'inner: loop {
                count += 1;
                if count == 1 {
                    break 'inner;
                }
                if count == 3 {
                    break 'outer;
                }
            }
        }
        assert_eq!(count, 3);
    }

    #[test]
    fn test_while_loop() {
        let mut sum = 0;
        let mut i = 1;
        while i <= 5 {
            sum += i;
            i += 1;
        }
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_for_loop() {
        let arr = [1, 2, 3, 4, 5];
        let mut sum = 0;
        for &x in &arr {
            sum += x;
        }
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_match_expression() {
        let value = match Coin::Dime {
            Coin::Penny => 1,
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        };
        assert_eq!(value, 10);
    }

    #[test]
    fn test_range() {
        let sum: i32 = (1..=5).sum();
        assert_eq!(sum, 15);
    }
}
