<div align="center">

# 春戊客户端 V3.0.0

**面向浙江省春晖中学校园内网环境的 Rust + Tauri v2 跨平台桌面客户端**

[![Version](https://img.shields.io/badge/release-v3.0.0--beta.5-0f6cbd?style=flat-square)](https://github.com/RS114514/cwu-next/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2021%20Edition-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2-24c8db?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Platforms](https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20macOS%2010.15%2B-334155?style=flat-square)](https://github.com/RS114514/cwu-next/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/RS114514/cwu-next/build.yml?branch=main&style=flat-square&label=CI)](https://github.com/RS114514/cwu-next/actions)

轻量极速 · 原生内嵌浏览器 · 实时同步春晖任意门 · Windows 8 经典磁贴过渡动画

[下载最新版本](https://github.com/RS114514/cwu-next/releases/latest) · [界面预览](#界面预览) · [性能对比](#性能与体积优化) · [本地开发](#本地开发与构建)

</div>

---

## 界面预览

![春戊客户端 — 春晖任意门浅色模式](docs/images/anydoor-light.png)

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/anydoor-dark.png" alt="深色模式" />
      <br /><sub><b>深色模式（支持跟随系统自动切换）</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/subject-tools.png" alt="学科工具" />
      <br /><sub><b>学科工具页（与远程页面实时同步）</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/images/embedded-browser.png" alt="应用内浏览器与 Windows 8 启动过渡" width="88%" />
      <br /><sub><b>单窗口应用内浏览器顶栏 + Windows 8 磁贴 180° 3D 翻转启动与 Metro 五点加载过渡</b></sub>
    </td>
  </tr>
</table>

---

## 核心特性

- **校园网全链路直连**：全部 HTTP 客户端强制 `.no_proxy()` 绕过系统代理，完整适配新版校园网登录协议（默认 `autoLogoutTime=14d`、自动提取并提交 `csrfmiddlewaretoken` 与 `X-CSRFToken`），纯内网环境下稳定可靠。
- **实时同步春晖任意门 & 学科工具**：通过本地 `127.0.0.1` 反向代理实时拉取校内任意门最新页面与接口，网页迭代无需重新发版；断网或校外环境自动无缝回退至内嵌离线快照。
- **单窗口应用内浏览器**：点击任意门或学科工具磁贴直接在同一窗口内打开，顶栏统一为三栏对齐布局（左侧单个 **「← 返回」** 胶囊按钮、居中标题、右侧刷新 `↻` 与外部打开 `↗`），告别反复弹出黑框或额外窗口。
- **正宗 Windows 8 磁贴动态体验（纯本地注入）**：
  - 官方 Win8 非线性减速曲线（`cubic-bezier(0.1, 0.9, 0.2, 1)`）按列错峰滑入；
  - 克制的 Metro 按压倾角（最大 `±4.5°` / 中心轻按），`pointerdown` 缓存布局 + `rAF` 节流，全程零重排；
  - **离屏预加载 + 180° 3D 翻转启动**：翻转动画与目标网页并行加载，绘制就绪（`+65ms` 帧稳定）后再无缝显现，慢站点自动浮现 Metro 五点脉冲动画，彻底告别白屏闪跳；
  - **共享元素返回落位**：仅隐藏原磁贴槽位，反向翻转卡片像素级落回原位后柔和淡出交叉过渡；
  - 编辑模式（`body.admin`）与系统「减弱动态效果」下自动避让。
- **外观与细节打磨**：浅色 / 深色模式支持一键跟随系统；统一优化中文渲染字体栈（自动匹配系统 `HarmonyOS Sans SC` / `MiSans` / `PingFang SC` / `Microsoft YaHei UI`）；修复 macOS 红绿灯垂直居中对齐与双平台窗口阴影圆角。

---

## 性能与体积优化

相比原版 `v2.13.1`（Electron 22），`V3.0.0` 从运行时、渲染层、网络代理到编译参数进行了全链路重构与深度调优：

| 维度 | 原版 Electron `v2.13.1` | 春戊 `V3.0.0`（Rust + Tauri v2） |
| --- | --- | --- |
| 运行时体积 | 内置 `158 MB` Electron 22 + `.NET updater.exe` + `koffi.node` | 调用系统原生 WebView2 / WKWebView，无浏览器内核冗余 |
| 字体资源 | 内置 `65.5 MB` 静态 `MiSans-*.ttf` | 仅保留 `Material Design Icons` woff2，系统字体零开销回落 |
| 发布构建优化 | JS 打包解释执行 | `opt-level = 3` + **ThinLTO** + `codegen-units = 1` + `panic = "abort"` + 符号剥离 |
| 内嵌浏览器二次打开 | 每次创建/销毁进程或弹窗 | **温热子 WebView 停靠复用**（隐藏移至离屏并置空，二次唤醒 `< 2ms`） |
| 任意门本地反代缓存 | 无内存热缓存，断网反复超时 | **RAM `RwLock` 热缓存**（128 项 / 8 MiB）+ **零拷贝 `Bytes` 预注入回退** + 异步 `spawn_blocking` 落盘 |
| 离线容灾响应 | 每次请求等待 TCP 超时 | **`10s` `AtomicU64` 离线熔断器**（连续 10 次离线请求 `< 120ms`；手动刷新自动重置） |
| 网络连接与启动 | 串行初始化 | `tcp_nodelay(true)` + 每主机 16 空闲连接池 + 短连接超时 + `tokio::try_join!` 双代理并行启动 |
| 动效渲染性能 | 高频 DOM 布局读取 | `pointerdown` 缓存 Rect + `rAF` 节流，严格隔离 `preserve-3d` 合成层（无 `will-change: opacity` 扁平化） |

---

## 下载与安装

前往 [**Releases 页面**](https://github.com/RS114514/cwu-next/releases/latest) 下载对应平台的安装包（文件名直接包含完整版本号）：

| 平台 | 文件名 | 说明 |
| --- | --- | --- |
| Windows 10/11 (x64) | `cwu-v3.0.0-beta.5-windows-x64-setup.exe` | NSIS 离线安装包（推荐） |
| Windows 10/11 (x64) | `cwu-v3.0.0-beta.5-windows-x64-portable.exe` | 单文件免安装便携版 |
| macOS Apple Silicon (M 系列) | `cwu-v3.0.0-beta.5-macos-arm64.dmg` | arm64 安装镜像（Ad-hoc 签名） |
| macOS Intel | `cwu-v3.0.0-beta.5-macos-x64.dmg` | x64 安装镜像（Ad-hoc 签名） |
| 校验文件 | `SHA256SUMS.txt` | 全部产物 SHA-256 校验值 |

> **macOS 首次启动提示**：构建产物已启用 Ad-hoc 签名（`APPLE_SIGNING_IDENTITY: "-"`），但尚未进行 Apple 开发者公证。首次打开若提示无法验证，请前往 **系统设置 → 隐私与安全性 → 仍要打开** 放行；如需开启开机自启动，请先将应用拖入「应用程序」文件夹。

> **关于离线快照**：仓库仅内置了任意门与学科工具主页的离线快照（`index.html`、`xueke.html`、校徽及 4 份状态 JSON），各子网页工具需在校园内网环境下实时访问。

---

## 目录结构

```text
cwu-next/
├── Cargo.toml                  # Workspace 与 ThinLTO Release 优化配置
├── docs/images/                # README 高清实拍预览图
├── frontend/                   # 瘦身后的前端界面 + cwu-shim.js + 跨平台主题样式
├── crates/
│   ├── cwu-core/               # 纯 Rust 核心：登录/CSRF/API/热缓存反代/Neffos WS/更新验签/配置
│   ├── cwu-platform/           # 原生封装：Windows (Win32/注册表) & macOS (AppleScript/LaunchAgent/Finder)
│   └── cwu-tauri/              # Tauri v2 外壳：温热子 WebView、托盘、单实例、全部 IPC 通道
├── .github/workflows/build.yml # Windows x64 + macOS (arm64/x64) 自动构建与版本化发布 CI
└── archive/                    # 历史归档（原版 Electron 客户端与早期 UI 原型，只读保存）
```

> 历史代码已归档至 [`archive/`](./archive/)，快照标签：`archive/legacy-electron-and-ui`（`cfb975a`）。

---

## 内网配置覆盖

配置文件位于系统配置目录下的 `cwu/preference.json`（Windows: `%APPDATA%\cwu\preference.json`，macOS: `~/Library/Application Support/cwu/preference.json`），兼容原版全部字段，并支持以下可选覆盖项：

```json
{
  "apiEndpoint": "10.181.201.165:1908/",
  "loginBaseUrl": "http://10.181.200.3",
  "anydoorBaseUrl": "http://10.181.201.182:3008",
  "autoLogoutTime": "14d",
  "updateUrl": "http://10.181.201.165:1908/api/update?v=3.0.0",
  "updatePublicKeyPem": "-----BEGIN PUBLIC KEY-----\n..."
}
```

### 平台差异

- **壁纸自动切换**：Windows 使用 `SystemParametersInfoW`；macOS 使用 `System Events` AppleScript（首次需授权自动化权限）。
- **开机自启动**：Windows 写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`；macOS 写入 `~/Library/LaunchAgents/com.17zuonie.cwu.plist`。
- **在文件夹中显示**：Windows 调用 `explorer.exe /select,`；macOS 调用 `open -R`（Finder）。

---

## 本地开发与构建

```bash
# 1. 前端脚本语法检查
node --check frontend/cwu-shim.js && node --check crates/cwu-core/assets/anydoor-bridge.js

# 2. 运行核心与跨平台单元测试
cargo test --workspace --exclude cwu-tauri

# 3. 检查全部 crate 编译（含 Tauri v2）
cargo check --workspace

# 4. 构建离线安装包（Windows 输出 NSIS .exe，macOS 输出 .dmg）
cd crates/cwu-tauri && npx @tauri-apps/cli@^2 build
```
