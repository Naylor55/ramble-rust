# 聆Music - 黑金版

> 基于 Tauri v2 + Rust 的跨平台桌面音乐播放器，适配 Windows & macOS

<p align="center">
  <img src="聆Music_黑金版.ico" width="96" height="96" alt="icon" />
</p>

---

## 技术栈

| 层 | 技术 |
|---|---|
| 框架 | Tauri v2 |
| 后端 | Rust + reqwest + tokio |
| 前端 | Vanilla HTML5 / CSS3 / JavaScript |
| 音频 | HTML5 Audio API |
| 设计 | 黑金主题 (CSS Variables) |

## 功能

- **搜索** — 网易云音乐元数据搜索，支持热门标签 & `Ctrl+K` 快捷聚焦
- **多平台** — 支持网易云 / QQ / 酷我 / 酷狗 / 咪咕 五个音源平台
- **多音质** — 标准 (128k) / HQ (320k) / 无损 (FLAC)，切换平台自动刷新音质列表
- **播放控制** — 播放/暂停、上下首、进度条点击 & 拖拽、音量调节 & 静音
- **播放模式** — 列表循环 / 单曲循环 / 随机播放
- **播放列表** — 添加/移除歌曲，数据持久化到 localStorage
- **播放历史** — 自动记录最近 100 首
- **搜索防抖** — 输入 400ms 防抖，回车立即搜索

## 项目结构

```
ramble-music-rust/
├── core/                            # 平台无关核心 crate
│   ├── Cargo.toml                   #   只依赖 reqwest / serde / tokio
│   └── src/
│       ├── lib.rs                   #   入口 + AppServices 容器
│       ├── models.rs                #   Song, SearchRequest, ResolveRequest ...
│       ├── http_client.rs           #   HTTP 封装 (reqwest, 15s 超时, Chrome UA)
│       ├── search.rs                #   网易云搜索 (music.163.com/api/search/get)
│       └── resolver.rs              #   播放 URL 三级 fallback 解析
│
├── src-tauri/                       # Tauri 桌面壳
│   ├── Cargo.toml                   #   依赖 tauri2 + ling-music-core
│   ├── tauri.conf.json              #   窗口/打包配置
│   ├── capabilities/                #   插件权限声明
│   └── src/
│       ├── main.rs                  #   入口
│       ├── lib.rs                   #   Builder + 插件 + 命令注册
│       └── commands/mod.rs          #   薄适配层 → 转发到 core
│
├── src/                             # 前端 (Vanilla JS, Tauri frontendDist 直接托管)
│   ├── index.html                   #   单页布局 (侧边栏 + 主区 + 底部播放栏)
│   ├── css/style.css                #   黑金主题 (CSS 变量, ~1040 行)
│   └── js/
│       ├── api.js                   #   Tauri IPC 桥接 (invoke wrapper)
│       ├── app.js                   #   初始化 / 导航 / 平台音质选择器 / Toast
│       ├── player.js                #   播放控制 / 播放列表 / 历史 / 音量 / 进度
│       └── search.js                #   搜索防抖 / 热门标签 / 结果渲染
│
├── play-test.js                     # 播放测试脚本
├── sandbox.js                       # 沙箱调试脚本
├── 聚合音源 特供版.js                 # 参考音源 (洛雪格式)
└── [独家音源] v4.0.js                # 参考音源 (洛雪格式)
```

## 后端 API (Tauri Commands)

| 命令 | 类型 | 说明 |
|---|---|---|
| `search_songs` | `request -> songs[]` | 通过网易云 API 搜索歌曲元信息 |
| `get_play_url` | `request -> url` | 三级 fallback 解析播放链接 (星海主 → 星海备 → huibq) |
| `get_quality_list` | `platform -> string[]` | 获取指定平台可用音质 |
| `get_platforms` | `() -> platform[]` | 获取支持的平台列表 |

### 架构

```
┌──────────────────────────────────────────────┐
│  Frontend (src/)                             │
│  ┌─────────┐  ┌──────────┐  ┌────────────┐  │
│  │ Search  │  │ Player   │  │  Playlist   │  │
│  │ Module  │  │ (Audio)  │  │  & History  │  │
│  └────┬────┘  └────┬─────┘  └──────┬──────┘  │
│       │            │               │         │
│  ┌────┴────────────┴───────────────┴────┐    │
│  │         api.js (Tauri invoke)        │    │
│  └────────────────┬─────────────────────┘    │
├───────────────────┼──────────────────────────┤
│  Tauri Shell      │                          │
│  commands/mod.rs  │  薄适配层                  │
├───────────────────┼──────────────────────────┤
│  ling-music-core  │  纯 Rust，零 Tauri 依赖    │
│  ┌────────────────┴─────────────────────┐    │
│  │  AppServices → SearchService         │    │
│  │              → ResolverService       │    │
│  │              → HttpClient (reqwest)  │    │
│  └────────────────┬─────────────────────┘    │
├───────────────────┼──────────────────────────┤
│  External APIs    │                          │
│  music.163.com    music-api.gdstudio.xyz     │
│                   music-dl.sayqz.com         │
│                   api.huibq.com              │
└──────────────────────────────────────────────┘
```

> **移动端复用**：`core/` 是零依赖 Tauri 的纯业务逻辑。未来添加 Tauri Mobile / React Native 端时，只需在 `mobile/` 中引入 `ling-music-core`，写一个薄的命令适配层，UI 完全独立开发。

## 快速开始

### 环境要求

- [Rust](https://rustup.rs/) 1.70+
- [Tauri CLI](https://v2.tauri.app/start/create-project/) v2

Windows 需额外安装 [Microsoft Visual C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)。

> **可选**：若需要生成 MSI 安装包，还需安装 [WiX Toolset 3.14](https://wixtoolset.org/docs/wix3/)。不安装时 Tauri 会尝试自动下载，国内网络可能连接失败，参见[常见构建问题](#常见构建问题)。

### 开发模式

```bash
cd ramble-music-rust

# 安装 Tauri CLI v2 (若未安装)
cargo install tauri-cli --version "^2"

# 启动开发服务器
cargo tauri dev
```

### 生产构建

```bash
cargo tauri build
```

编译产物位于 `src-tauri/target/release/bundle/`，可执行文件位于 `src-tauri/target/release/ling-music.exe`。

## 常见构建问题

### WiX 下载失败：`Connection refused`

**现象**：`cargo tauri build` 在最后打包阶段报：

```
Info Verifying wix package
Info https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip
Error failed to bundle project `io: Connection refused`
```

**原因**：`tauri.conf.json` 中 `"targets": "all"` 会同时构建 MSI 和 NSIS 两种安装包。MSI 依赖 WiX Toolset，本地未安装时 Tauri 自动从 GitHub 下载，国内网络访问 GitHub Releases 常触发连接拒绝。

**修复方案（二选一）**：

**方案 A（推荐）**：在 `src-tauri/tauri.conf.json` 中将 `targets` 改为仅 NSIS，跳过 WiX 依赖：

```json
{
  "bundle": {
    "active": true,
    "targets": ["nsis"],
    ...
  }
}
```

NSIS 安装包无需 WiX，Tauri 内置 NSIS 支持，功能上完全够用（生成 `.exe` 安装程序）。

**方案 B**：手动安装 WiX Toolset：

1. 下载 [WiX 3.14 binaries](https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip)
2. 解压到本地目录（如 `C:\wix314`）
3. 将解压目录添加到系统 `PATH` 环境变量
4. 重新执行 `cargo tauri build`

### Bundle Identifier 警告

**现象**：

```
Warn The bundle identifier "com.lingmusic.app" ends with `.app`.
     This is not recommended because it conflicts with the application
     bundle extension on macOS.
```

**原因**：macOS 上 `.app` 是应用包目录扩展名，identifier 以 `.app` 结尾可能产生歧义。

**修复**：将 `tauri.conf.json` 中 `identifier` 改为不含 `.app` 后缀的形式，例如 `com.lingmusic.player` 或 `com.lingmusic.desktop`。

### `__TAURI_BUNDLE_TYPE` 变量未找到

**现象**：

```
Warn Failed to add bundler type to the binary: __TAURI_BUNDLE_TYPE variable not found in binary.
```

**原因**：`tauri-cli` 与 `tauri` crate 版本不一致，或 `tauri-build` 版本与 `tauri` 不匹配。

**修复**：确保以下依赖版本对齐：

```toml
# src-tauri/Cargo.toml
[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
```

并更新 Tauri CLI：`cargo install tauri-cli --version "^2" --force`

## 设计说明

设计参考「聆Music 黑金版」风格，使用 CSS 变量统一管理色彩体系。

```
主题色板
── 背景
  #08080a  主背景 (深邃黑)
  #0a0a0e  侧边栏
  #0e0e12  次级背景
  #141418  表面元素

── 金色系
  #c9a96e  主金色 (按钮/高亮/进度条)
  #d4af37  金属金 (hover 态)
  #b8944a  柔和金
  #8a7040  暗金色 (滚动条)

── 文字
  #e8e0d0  主文字
  #9a9080  次要文字
  #605850  辅助文字
```

## 播放源说明

项目根目录包含两个音源脚本作为参考（`聚合音源 特供版.js` / `[独家音源] v4.0.js`），采用 **洛雪音乐** (LX Music) 音源格式。

当前 `core/` 直接通过 HTTP 对接三级 fallback API 解析播放链接：

1. **星海主** — `music-api.gdstudio.xyz`
2. **星海备** — `music-dl.sayqz.com`
3. **HuibQ** — `api.huibq.com`

如需加载 JS 音源脚本，可在 `core/` 中集成 `deno_core` 或 `rquickjs`。扩展只需修改 `core/`，所有端自动生效。

## 许可

MIT
