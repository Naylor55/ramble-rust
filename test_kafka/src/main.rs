use kafka::client::{KafkaClient, SecurityConfig};
use kafka::error::Error as KafkaError;

fn main() {
    let bootstrap_server = "192.168.1.132:9092".to_string();
    let username = "admin".to_string();
    let password = "Ap2uH77YyYW5n8ddFHt7".to_string();

    println!("正在尝试连接 Kafka 集群: {} ...", bootstrap_server);

    // 1. 创建基础客户端
    let mut client = KafkaClient::new(vec![bootstrap_server]);

    // 2. 配置 SASL/PLAIN 认证
    // kafka 0.10 版本内置了优雅的安全配置支持
    let security_config = SecurityConfig::new(
        kafka::client::SecurityProtocol::SaslPlaintext,
    )
    .with_sasl_plain(username, password);

    // 3. 将安全配置应用到客户端
    client.set_security(security_config);

    // 4. 尝试加载集群元数据（这一步会真正发起网络连接并验证连接和 SASL 账号密码）
    println!("正在拉取元数据以验证 SASL 认证...");
    match client.load_metadata_all() {
        Ok(_) => {
            println!("✅ 成功连接到 Kafka 代理！");
            
            // 5. 打印获取到的 Topic 列表作为完全成功的证明
            let topics = client.topics();
            println!("🎉 认证完全成功！当前集群中的 Topics 有:");
            for topic in topics.names() {
                println!(" - {}", topic);
            }
        }
        Err(e) => {
            eprintln!("❌ 连接或认证失败！错误信息: {:?}", e);
        }
    }
}