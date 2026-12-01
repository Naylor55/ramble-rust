import sys
from kafka import KafkaAdminClient

def test_kafka_connection():
    bootstrap_server = "192.168.1.132:9092"
    username = "admin"
    password = "Ap2uH77YyYW5n8ddFHt7"

    print(f"正在尝试连接 Kafka 集群: {bootstrap_server} ...")

    try:
        # 创建一个管理客户端来测试连接与认证
        # 纯 Python 实现 SASL_PLAINTEXT / PLAIN 认证
        admin_client = KafkaAdminClient(
            bootstrap_servers=[bootstrap_server],
            security_protocol="SASL_PLAINTEXT",
            sasl_mechanism="PLAIN",
            sasl_plain_username=username,
            sasl_plain_password=password,
            request_timeout_ms=5000  # 设置 5 秒超时
        )
        
        print("✅ 成功建立基础连接！")
        print("正在拉取 Topic 列表以验证 SASL 认证...")
        
        # 获取所有的 Topic 列表（这会触发实际的 SASL 认证请求）
        topics = admin_client.list_topics()
        
        print("🎉 认证完全成功！")
        print(f"当前集群中的 Topics 有: {topics}")
        
        # 关闭连接
        admin_client.close()

    except Exception as e:
        print(f"❌ 连接或认证失败！错误信息:\n{e}", file=sys.stderr)

if __name__ == "__main__":
    test_kafka_connection()