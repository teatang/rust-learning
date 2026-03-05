// ========================================
// 5. 所有权与借用
// ========================================

/// 所有权规则：
/// 1. 每个值都有一个所有者
/// 2. 同一时刻只能有一个所有者
/// 3. 当所有者离开作用域时，值会被丢弃

/// 演示所有权转移
fn ownership_transfer() {
    let s1 = String::from("hello");  // s1 拥有 String 的所有权
    let s2 = s1;                      // 所有权从 s1 转移到 s2

    // println!("{}", s1);  // 错误：s1 不再有效
    println!("s2 = {}", s2);  // 正确

    // 基本类型（Copy trait）不转移所有权
    let x = 5;
    let y = x;  // 复制（不是移动）
    println!("x = {}, y = {}", x, y);  // 两者都有效
}

/// 演示函数中的所有权
fn take_ownership(s: String) {
    println!("收到所有权: {}", s);
}  // s 在这里被丢弃

fn make_string() -> String {
    String::from("hello")
}

/// 借用（引用）
fn borrow(s: &String) -> usize {
    s.len()
}  // s 不被丢弃

/// 可变引用
fn modify(s: &mut String) {
    s.push_str(", world");
}

pub fn run_demo() {
    println!("--- 5. 所有权与借用 ---");

    ownership_transfer();

    let s1 = String::from("hello");
    take_ownership(s1);
    // println!("{}", s1);  // 错误：s1 已被移动

    let s2 = make_string();
    println!("s2 = {}", s2);

    // 借用
    let s3 = String::from("hello");
    let len = borrow(&s3);
    println!("借用长度: {}", len);
    println!("借用后 s3 仍然有效: {}", s3);

    // 可变借用
    let mut s4 = String::from("hello");
    modify(&mut s4);
    println!("可变借用后: {}", s4);

    // 借用规则：同一时刻只能有一个可变引用或多个不可变引用
    let mut s5 = String::from("hello");
    let r1 = &s5;
    let r2 = &s5;
    // let r3 = &mut s5;  // 错误：不可变引用存在时不能创建可变引用
    println!("不可变引用: r1 = {}, r2 = {}", r1, r2);

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ownership_transfer() {
        let s1 = String::from("test");
        let s2 = s1;
        // assert_eq!(s1.len(), 4);  // 错误：s1 已移动
        assert_eq!(s2.len(), 4);
    }

    #[test]
    fn test_copy_types() {
        let x = 5;
        let y = x;
        assert_eq!(x, 5);
        assert_eq!(y, 5);
    }

    #[test]
    fn test_borrow() {
        let s = String::from("hello");
        let len = borrow(&s);
        assert_eq!(len, 5);
    }

    #[test]
    fn test_mutable_borrow() {
        let mut s = String::from("hello");
        modify(&mut s);
        assert_eq!(s, "hello, world");
    }

    #[test]
    fn test_immutable_borrow_multiple() {
        let s = String::from("hello");
        let r1 = &s;
        let r2 = &s;
        assert_eq!(r1.len(), r2.len());
    }
}
