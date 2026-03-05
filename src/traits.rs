// ========================================
// 13. Trait 与 Trait Bound
// ========================================

use std::fmt;

/// 定义 Trait（类似其他语言的接口）
pub trait Summary {
    // 方法签名
    fn summarize(&self) -> String;

    // 默认实现
    fn summarize_author(&self) -> String {
        String::from("(Unknown)")
    }

    // 默认实现可以调用其他方法
    fn full_summary(&self) -> String {
        format!("{} -- {}", self.summarize(), self.summarize_author())
    }
}

/// 为类型实现 Trait
#[derive(Debug)]
pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }

    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

#[derive(Debug)]
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

/// Trait 作为参数
fn notify(item: &impl Summary) {
    println!("新闻速递: {}", item.summarize());
}

/// Trait Bound 语法
fn notify_bound<T: Summary>(item: &T) {
    println!("新闻速递: {}", item.summarize());
}

/// 多重 Trait Bound
fn notify_multiple(item: &(impl Summary + fmt::Display)) {
    println!("{}", item);
}

/// 使用 + 和括号
fn some_function<T: fmt::Display + Clone, U: Clone + fmt::Debug>(t: T, u: U) -> String {
    format!("t: {}, u: {:?}", t, u)
}

/// where 子句
fn some_function_where<T, U>(t: T, u: U) -> String
where
    T: fmt::Display + Clone,
    U: fmt::Debug + Clone,
{
    format!("t: {}, u: {:?}", t, u)
}

/// 返回实现了 Trait 的类型
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("当然，作为一个人的一生"),
        reply: false,
        retweet: false,
    }
}

/// 使用 Trait Bound 有条件地实现方法
struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Pair { x, y }
    }
}

// 只有当 T 实现了 Display + PartialOrd 时才实现 cmp_display
impl<T: fmt::Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("最大的是 x = {}", self.x);
        } else {
            println!("最大的是 y = {}", self.y);
        }
    }
}

/// Trait Bound 用于条件化地实现 trait
#[derive(Debug)]
struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

pub fn run_demo() {
    println!("--- 13. Trait 与 Trait Bound ---");

    // 使用实现了 Trait 的类型
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("当然，作为一个人的一生"),
        reply: false,
        retweet: false,
    };

    let article = NewsArticle {
        headline: String::from("Rust 发布了新版本"),
        location: String::from("北京"),
        author: String::from("张三"),
        content: String::from("Rust 1.70 版本带来了一些新特性"),
    };

    println!("Tweet 摘要: {}", tweet.summarize());
    println!("Article 摘要: {}", article.summarize());
    println!("完整摘要: {}", tweet.full_summary());

    // Trait 作为参数
    notify(&tweet);
    notify(&article);

    // 返回实现了 Trait 的类型
    let summary = returns_summarizable();
    println!("返回的摘要: {}", summary.summarize());

    // 条件实现方法
    let pair = Pair::new(5, 10);
    pair.cmp_display();

    // Display trait bound
    let wrapper = Wrapper(vec![String::from("hello"), String::from("world")]);
    println!("Wrapper: {}", wrapper);

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tweet_summary() {
        let tweet = Tweet {
            username: String::from("test"),
            content: String::from("test content"),
            reply: false,
            retweet: false,
        };
        assert!(tweet.summarize().contains("test"));
    }

    #[test]
    fn test_article_summary() {
        let article = NewsArticle {
            headline: String::from("Headline"),
            location: String::from("Location"),
            author: String::from("Author"),
            content: String::from("Content"),
        };
        assert!(article.summarize().contains("Headline"));
    }

    #[test]
    fn test_full_summary() {
        let tweet = Tweet {
            username: String::from("test"),
            content: String::from("content"),
            reply: false,
            retweet: false,
        };
        assert!(tweet.full_summary().contains("test"));
        assert!(tweet.full_summary().contains("content"));
    }

    #[test]
    fn test_returns_summarizable() {
        let summary = returns_summarizable();
        assert!(summary.summarize().contains("horse_ebooks"));
    }

    #[test]
    fn test_pair_cmp_display() {
        let p1 = Pair::new(5, 10);
        p1.cmp_display(); // 应该打印 y

        let p2 = Pair::new(10, 5);
        p2.cmp_display(); // 应该打印 x
    }
}
