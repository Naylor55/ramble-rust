use async_stream::stream;
use futures::StreamExt;
use std::pin::pin;
use std::time::Duration;

fn temperature_sensor_stream() -> impl futures::Stream<Item = f64> {
    stream! {
        let mut temp = 25.0;
        for i in 1..=5 {
            tokio::time::sleep(Duration::from_millis(500)).await;
            temp += (i as f64) * 0.5;
            // 是“暂停当前异步块的执行，并将 temp 的当前值作为当前批次的数据产出（发射）给消费者，同时把控制权交还给调用者。
            yield temp;
        }
    }
}

#[tokio::main]
async fn main() {
    let raw_stream = temperature_sensor_stream();
    
    // 使用 pin! 宏将流固定在栈上，满足 StreamExt::next() 的 Unpin 约束
    let mut stream = pin!(raw_stream);

    println!("开始监听实时温度流...");

    while let Some(temperature) = stream.as_mut().next().await {
        println!("收到最新温度数据: {:.1} °C", temperature);
    }

    println!("数据流已结束。");
}