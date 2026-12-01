# 🗺 DiskMap v0.2 — 磁盘空间可视化分析工具

## 新增：图形化路径选择器（Web UI）

```bash
cargo build --release
./target/release/diskmap --serve          # 默认端口 7317，自动打开浏览器
./target/release/diskmap --serve --port 8080
```

打开后界面顶部有「路径输入栏」：

- **盘符快捷按钮**：Windows 下自动探测 C:\ ~ Z:\ 各分区；Linux/macOS 下列出 /, /home, /tmp, 当前目录、主目录等
- **手动输入框**：直接粘贴/输入任意路径，如 `D:\Projects` 或 `/var/log`，回车即可扫描
- **深度选择**：2~6 层 / 无限
- **开始扫描按钮**：触发后端 `/scan` 接口，返回 Treemap 数据并实时绘制
- 加载中显示遮罩动画；路径不存在时顶部弹出错误提示并震动输入框

## 命令行模式（不变）

```bash
diskmap C:\Users --depth 3                 # 终端树形视图
diskmap D:\ --html report.html             # 生成独立 HTML 报告
diskmap . --format list -n 30              # 大文件排行榜
diskmap . --format json > tree.json        # 导出 JSON
diskmap                                     # 不带参数 = 自动进入 Web UI
```

## 后端接口

| 接口 | 说明 |
|------|------|
| `GET /` | 返回 Web UI (launcher.html) |
| `GET /drives` | 返回可用盘符/挂载点列表 `[{label, path}]` |
| `POST /scan` | body `{"path":"C:\\Users","depth":4}` → 返回 treemap 矩形数据 + 统计信息 |

## 编译依赖

新增 `tiny_http = "0.12"`（轻量内嵌 HTTP 服务器，无需 tokio/外部运行时）。
