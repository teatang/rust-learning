// ========================================
// 16. Rust 中的异步编程（async/await）
// ========================================

use std::time::Duration;

/// 简单的 async 函数
async fn hello_async() {
    println!("Hello, async world!");
    // 模拟一些异步操作
    tokio::time::sleep(Duration::from_millis(100)).await;
    println!("Async 操作完成");
}

/// 返回值的 async 函数
async fn fetch_data() -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    String::from("获取到的数据")
}

/// 使用 async/.await 块
fn async_block_demo() {
    let _future = async {
        let result = fetch_data().await;
        println!("结果: {}", result);
    };

    // 需要运行时来执行 future
    // 在 tokio runtime 中运行
}

/// 多个 async 操作
async fn multiple_async() {
    let start = std::time::Instant::now();

    // 并发执行多个任务
    let h1 = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        "任务1完成"
    });

    let h2 = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        "任务2完成"
    });

    // 等待所有任务完成
    let r1 = h1.await.unwrap();
    let r2 = h2.await.unwrap();

    println!("{} - {}", r1, r2);
    println!("总耗时: {:?}", start.elapsed());
}

/// join! 宏 - 并发等待多个 futures
async fn join_demo() {
    let f1 = async { 1 };
    let f2 = async { 2 };

    // 并发执行，返回所有结果
    let (result1, result2) = tokio::join!(f1, f2);
    println!("join 结果: {} + {} = {}", result1, result2, result1 + result2);
}

/// try_join! - 处理错误
async fn try_join_demo() -> Result<(String, String), &'static str> {
    let f1 = async { Ok::<_, &str>("result1".to_string()) };
    let f2 = async { Ok::<_, &str>("result2".to_string()) };

    tokio::try_join!(f1, f2)
}

/// select! - 多个 futures 中最先完成的
async fn select_demo() {
    use tokio::time::timeout;

    let result = timeout(
        Duration::from_millis(100),
        async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            "慢操作"
        }
    ).await;

    match result {
        Ok(value) => println!("结果: {}", value),
        Err(_) => println!("超时！"),
    }
}

/// 使用 tokio::select! 同时处理多个通道
async fn select_channels() {
    use tokio::sync::mpsc;

    let (tx1, mut rx1) = mpsc::channel(10);
    let (tx2, mut rx2) = mpsc::channel(10);

    // 发送者
    let tx1_clone = tx1.clone();
    tokio::spawn(async move {
        tx1_clone.send("从通道1").await.unwrap();
    });

    tokio::spawn(async move {
        tx2.send("从通道2").await.unwrap();
    });

    // 使用 select! 接收
    tokio::select! {
        msg = rx1.recv() => {
            println!("收到: {:?}", msg);
        }
        msg = rx2.recv() => {
            println!("收到: {:?}", msg);
        }
    }
}

/// Stream（异步迭代器）
fn stream_demo() {
    // Stream 示例需要 futures-util 依赖
    // 这里演示概念
    println!("Stream 示例: 使用 futures-util 库的 StreamExt trait");
}

/// async fn 返回 Pin 和 Box
async fn boxed_async() -> Box<dyn std::future::Future<Output = String> + Send> {
    Box::new(async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        String::from("boxed result")
    })
}

/// 使用 Arc 和 Mutex 共享状态
async fn shared_state() {
    use std::sync::Arc;
    use tokio::sync::Mutex;

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            let mut num = counter.lock().await;
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    let final_count = counter.lock().await;
    println!("最终计数: {}", final_count);
}

/// 运行时示例
fn runtime_demo() {
    // Tokio 运行时
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    rt.block_on(async {
        hello_async().await;
    });
}

pub fn run_demo() {
    println!("--- 16. 异步编程 ---");

    // 使用 tokio runtime 运行所有 async 示例
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    rt.block_on(async {
        hello_async().await;

        let data = fetch_data().await;
        println!("获取数据: {}", data);

        multiple_async().await;

        join_demo().await;

        match try_join_demo().await {
            Ok((r1, r2)) => println!("try_join: {}, {}", r1, r2),
            Err(e) => println!("错误: {}", e),
        }

        select_demo().await;

        select_channels().await;

        shared_state().await;

        println!("boxed_async 结果");
    });

    runtime_demo();

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::test;

    #[test]
    async fn test_hello_async() {
        hello_async().await;
    }

    #[test]
    async fn test_fetch_data() {
        let result = fetch_data().await;
        assert_eq!(result, "获取到的数据");
    }

    #[test]
    async fn test_join() {
        let f1 = async { 1 };
        let f2 = async { 2 };
        let (result1, result2) = tokio::join!(f1, f2);
        assert_eq!(result1 + result2, 3);
    }

    #[test]
    async fn test_try_join() {
        let result = try_join_demo().await;
        assert!(result.is_ok());
        let (r1, r2) = result.unwrap();
        assert_eq!(r1, "result1");
        assert_eq!(r2, "result2");
    }

    #[tokio::test]
    async fn test_shared_state() {
        use std::sync::Arc;
        use tokio::sync::Mutex;

        let counter = Arc::new(Mutex::new(0));

        let handle = tokio::spawn({
            let counter = Arc::clone(&counter);
            async move {
                let mut num = counter.lock().await;
                *num += 1;
            }
        });

        handle.await.unwrap();

        let final_count = counter.lock().await;
        assert_eq!(*final_count, 1);
    }
}
