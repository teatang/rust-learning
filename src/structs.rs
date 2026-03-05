// ========================================
// 7. 结构体（struct）和方法
// ========================================

/// 定义结构体
#[derive(Debug, Clone)]
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

/// 元组结构体
#[derive(Debug)]
struct Color(i32, i32, i32);

#[derive(Debug)]
struct Point(f64, f64);

/// 单元结构体（没有字段）
#[derive(Debug)]
struct AlwaysEqual;

impl User {
    /// 关联函数（不需要 self）
    fn new(username: String, email: String) -> User {
        User {
            username,
            email,
            active: true,
            sign_in_count: 1,
        }
    }

    /// 方法（第一个参数是 self）
    fn activate(&mut self) {
        self.active = true;
    }

    fn deactivate(&mut self) {
        self.active = false;
    }

    /// 只读方法
    fn is_active(&self) -> bool {
        self.active
    }

    /// 返回用户描述
    fn describe(&self) -> String {
        format!("User {} ({}) - {}", self.username, self.email,
                if self.active { "active" } else { "inactive" })
    }
}

impl Color {
    fn new(r: i32, g: i32, b: i32) -> Self {
        Color(r, g, b)
    }

    fn red(&self) -> i32 {
        self.0
    }
}

impl Point {
    fn origin() -> Point {
        Point(0.0, 0.0)
    }

    fn distance(&self, other: &Point) -> f64 {
        let dx = self.0 - other.0;
        let dy = self.1 - other.1;
        (dx * dx + dy * dy).sqrt()
    }
}

pub fn run_demo() {
    println!("--- 7. 结构体和方法 ---");

    // 创建 User 实例
    let user1 = User::new(
        String::from("alice"),
        String::from("alice@example.com"),
    );
    println!("创建用户: {:?}", user1);
    println!("用户描述: {}", user1.describe());

    // 修改可变实例
    let mut user2 = User {
        username: String::from("bob"),
        email: String::from("bob@example.com"),
        active: false,
        sign_in_count: 0,
    };
    println!("user2 激活前 active: {}", user2.is_active());
    user2.activate();
    println!("user2 激活后 active: {}", user2.is_active());

    // 元组结构体
    let black = Color(0, 0, 0);
    println!("颜色: {:?}", black);
    println!("红色分量: {}", black.red());

    // 单元结构体
    let _always_equal = AlwaysEqual;
    println!("单元结构体: {:?}", _always_equal);

    // Point 方法
    let p1 = Point::origin();
    let p2 = Point(3.0, 4.0);
    println!("点 p1: {:?}", p1);
    println!("点 p2: {:?}", p2);
    println!("p1 到 p2 的距离: {}", p1.distance(&p2));

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_new() {
        let user = User::new(
            String::from("testuser"),
            String::from("test@example.com"),
        );
        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");
        assert!(user.active);
        assert_eq!(user.sign_in_count, 1);
    }

    #[test]
    fn test_user_activate() {
        let mut user = User::new(
            String::from("test"),
            String::from("test@test.com"),
        );
        assert!(user.is_active());
        user.deactivate();
        assert!(!user.is_active());
        user.activate();
        assert!(user.is_active());
    }

    #[test]
    fn test_user_describe() {
        let user = User::new(
            String::from("alice"),
            String::from("alice@example.com"),
        );
        let desc = user.describe();
        assert!(desc.contains("alice"));
        assert!(desc.contains("alice@example.com"));
    }

    #[test]
    fn test_color() {
        let color = Color::new(255, 128, 0);
        assert_eq!(color.red(), 255);
    }

    #[test]
    fn test_point_origin() {
        let p = Point::origin();
        assert_eq!(p.0, 0.0);
        assert_eq!(p.1, 0.0);
    }

    #[test]
    fn test_point_distance() {
        let p1 = Point::origin();
        let p2 = Point(3.0, 4.0);
        assert_eq!(p1.distance(&p2), 5.0);
    }
}
