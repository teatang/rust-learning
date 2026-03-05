// ========================================
// 15. 常用标准库函数与实用宏
// ========================================

use std::collections::HashMap;

/// println! / print! 宏
fn print_macros() {
    print!("不使用换行的 print: ");
    println!("这是 println!");

    // 格式化
    println!("格式化: {}", format!("{:.2}", 3.14159));
    println!("二进制: {:b}", 42);
    println!("十六进制: {:x}", 255);
}

/// vec! 宏
fn vec_macros() {
    let v = vec![1, 2, 3, 4, 5];
    println!("vec! 宏创建: {:?}", v);

    // 初始化重复值
    let v2 = vec![0; 10];
    println!("重复初始化: {:?}", v2);
}

/// panic! 宏
fn panic_macro() {
    // panic!("这是一个恐慌");

    // 使用 unwrap 进行错误处理
    let x = Some(5).unwrap();
    println!("unwrap: {}", x);

    // expect 提供自定义消息
    let y = Some(10).expect("应该 Some");
    println!("expect: {}", y);
}

/// assert! 系列宏
fn assert_macros() {
    assert!(true, "条件应为 true");
    assert_eq!(2 + 2, 4, "2 + 2 应该等于 4");
    assert_ne!(2 + 2, 5, "2 + 2 不应该等于 5");
    println!("所有 assert! 通过");
}

/// dbg! 宏（调试输出）
fn dbg_macro() {
    let x = 5;
    let y = 10;
    dbg!(x + y);

    let z = dbg!(x * y);
    println!("z = {}", z);
}

/// env! 和 option_env! 宏
fn env_macros() {
    // env! 在编译时获取环境变量（不存在则编译错误）
    // let home = env!("HOME");

    // option_env! 返回 Option（不存在返回 None）
    if let Some(path) = option_env!("PATH") {
        println!("PATH 存在: {}", path.len());
    }
}

/// thread_local! 宏
fn thread_local_macro() {
    use std::cell::RefCell;
    thread_local! {
        static COUNTER: RefCell<i32> = RefCell::new(0);
    }

    COUNTER.with(|c| {
        *c.borrow_mut() += 1;
        println!("线程局部值: {}", *c.borrow());
    });
}

/// once_cell! 或 lazy_static!（需要外部依赖）
/// 这里演示概念

/// 迭代器常用方法
fn iterator_demo() {
    let v = vec![1, 2, 3, 4, 5];

    // map
    let v2: Vec<_> = v.iter().map(|x| x * 2).collect();
    println!("map: {:?}", v2);

    // filter
    let v3: Vec<_> = v.iter().filter(|x| *x % 2 == 0).collect();
    println!("filter 偶数: {:?}", v3);

    // fold
    let sum = v.iter().fold(0, |acc, x| acc + x);
    println!("fold 求和: {}", sum);

    // enumerate
    for (i, val) in v.iter().enumerate() {
        print!("({}:{}) ", i, val);
    }
    println!();

    // zip
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    let zipped: Vec<_> = a.iter().zip(b.iter()).collect();
    println!("zip: {:?}", zipped);
}

/// Box::new 和 std::mem 模块
fn memory_demo() {
    // 堆分配
    let boxed = Box::new(42);
    println!("Box: {}", boxed);

    // 交换值
    let mut a = 1;
    let mut b = 2;
    std::mem::swap(&mut a, &mut b);
    println!("swap: a={}, b={}", a, b);

    // 取走值
    let mut c = String::from("hello");
    let taken = std::mem::take(&mut c);
    println!("take: {}", taken);

    // 默认值 - zeroed 是 unsafe，需要 unsafe 块
    let x: i32 = unsafe { std::mem::zeroed() };
    println!("zeroed: {}", x);
}

/// Option 和 Result 方法
fn option_result_demo() {
    // Option 方法
    let x = Some(5);
    assert!(x.is_some());
    assert_eq!(x.unwrap_or(0), 5);

    let y: Option<i32> = None;
    assert!(y.is_none());
    assert_eq!(y.unwrap_or(10), 10);

    // map
    let z = Some(5).map(|x| x * 2);
    assert_eq!(z, Some(10));

    // and_then
    let nested = Some(Some(5)).flatten();
    assert_eq!(nested, Some(5));

    // Result 方法
    let ok: Result<i32, &str> = Ok(5);
    assert!(ok.is_ok());
    assert_eq!(ok.unwrap_or(0), 5);

    let err: Result<i32, &str> = Err("error");
    assert!(err.is_err());
    assert_eq!(err.unwrap_or(10), 10);

    // map_err
    let mapped = err.map_err(|e| format!("错误: {}", e));
    assert!(mapped.is_err());
}

/// HashMap 方法
fn hashmap_demo() {
    let mut map = HashMap::new();

    // entry API
    map.entry("key1").or_insert(10);
    map.entry("key1").or_insert(20);  // 不会覆盖

    println!("entry: {:?}", map);

    // 批量插入
    let keys = vec!["a", "b", "c"];
    let values = vec![1, 2, 3];
    for (k, v) in keys.into_iter().zip(values.into_iter()) {
        map.insert(k, v);
    }
    println!("批量插入: {:?}", map);
}

pub fn run_demo() {
    println!("--- 15. 常用标准库函数与实用宏 ---");

    print_macros();
    vec_macros();

    // panic_macro();  // 取消注释会 panic
    println!("panic! 示例已跳过（需要取消注释）");

    assert_macros();
    dbg_macro();
    env_macros();
    thread_local_macro();
    iterator_demo();
    memory_demo();
    option_result_demo();
    hashmap_demo();

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_macros() {
        let result = format!("{:.2}", 3.14159);
        assert_eq!(result, "3.14");
    }

    #[test]
    fn test_vec_macro() {
        let v = vec![1, 2, 3];
        assert_eq!(v.len(), 3);

        let v2 = vec![0; 5];
        assert_eq!(v2.len(), 5);
        assert_eq!(v2[0], 0);
    }

    #[test]
    fn test_assert_macros() {
        assert!(true);
        assert_eq!(2 + 2, 4);
        assert_ne!(2 + 2, 5);
    }

    #[test]
    fn test_iterator_map() {
        let v = vec![1, 2, 3];
        let doubled: Vec<_> = v.iter().map(|x| x * 2).collect();
        assert_eq!(doubled, vec![2, 4, 6]);
    }

    #[test]
    fn test_iterator_filter() {
        let v = vec![1, 2, 3, 4, 5];
        let evens: Vec<_> = v.iter().filter(|x| *x % 2 == 0).cloned().collect();
        assert_eq!(evens, vec![2, 4]);
    }

    #[test]
    fn test_iterator_fold() {
        let v = vec![1, 2, 3, 4, 5];
        let sum = v.iter().fold(0, |acc, x| acc + x);
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_option_methods() {
        let x = Some(5);
        assert_eq!(x.unwrap_or(0), 5);

        let y: Option<i32> = None;
        assert_eq!(y.unwrap_or(10), 10);

        let z = Some(5).map(|v| v * 2);
        assert_eq!(z, Some(10));
    }

    #[test]
    fn test_result_methods() {
        let ok: Result<i32, &str> = Ok(5);
        assert_eq!(ok.unwrap_or(0), 5);

        let err: Result<i32, &str> = Err("error");
        assert_eq!(err.unwrap_or(10), 10);
    }

    #[test]
    fn test_hashmap_entry() {
        let mut map = HashMap::new();
        map.entry("key").or_insert(10);
        map.entry("key").or_insert(20);
        assert_eq!(map.get("key"), Some(&10));
    }
}
