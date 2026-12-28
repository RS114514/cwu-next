# 春戊客户端 V3.0.0 (Rust + Tauri v2)

面向浙江省春晖中学校园内网环境（Windows 10 / 11）的 **1:1 Rust + Tauri v2** 重写版本。

- 完整保留原版 `v2.13.1` 界面外观与全部 41+ IPC 通道行为（通过 `frontend/cwu-shim.js` 桥接至 Tauri v2）。
- 彻底移除 `158 MB` Electron 22 运行时、`koffi.node`、`.NET updater.exe` 以及 `65.5 MB` 静态 `MiSans-*.ttf` 字体冗余（保留 `Material Design Icons` woff2，中文回落至系统 `MiSans` / `Microsoft YaHei UI`）。
- 修复新版校园网登录协议：默认附带 `autoLogoutTime=14d`、解析并提交 `csrfmiddlewaretoken` 与 `X-CSRFToken` 请求头、放宽登录成功判定，并修复 `cookie.get` 空值挂起问题。
- 全链路纯内网设计：所有 HTTP 客户端强制 `.no_proxy()` 绕过 Windows 系统代理；本地 `127.0.0.1` 反向代理解决 WebView2 跨域与凭证携带问题。

> 历史代码（原版 Electron 客户端与早期 UI 原型）均已归档至 [`archive/`](./archive/)，快照标签：`archive/legacy-electron-and-ui`（`cfb975a`）。

---

## 目录结构

```text
cwu-next/
├── Cargo.toml                  # Workspace (version = 3.0.0)
├── frontend/                   # 瘦身后的 v2.13.1 前端静态资源 + cwu-shim.js
├── crates/
│   ├── cwu-core/               # 纯 Rust 核心业务：登录/CSRF/收件箱/API/反代/Neffos WS/更新验签/配置
│   ├── cwu-win/                # Windows 原生封装：SystemParametersInfoW 壁纸、自启、工具启动、热更新替换
│   └── cwu-tauri/              # Tauri v2 外壳：托盘、单实例、动态窗体缩放、全部 IPC 通道映射
├── .github/workflows/          # Windows NSIS 离线安装包 CI 构建与自动发布
└── archive/                    # 历史归档（不再修改）
```

## 内网后端与后续自建配置

配置文件位于系统配置目录下的 `cwu/preference.json`（Windows 为 `%APPDATA%\cwu\preference.json`），完全兼容原版字段。此外支持以下可选覆盖字段，方便后续切换自建后端或调整登录时长：

```json
{
  "apiEndpoint": "10.181.201.165:1908/",
  "loginBaseUrl": "http://10.181.200.3",
  "autoLogoutTime": "14d",
  "updateUrl": "http://10.181.201.165:1908/api/update?v=3.0.0",
  "updatePublicKeyPem": "-----BEGIN PUBLIC KEY-----\n..."
}
```

## 本地开发与验证

```bash
# 运行核心单元测试（登录/CSRF、收件箱解析、RSA+AES-GCM+SHA3-512 更新验签、Neffos WS、本地反代、目录与配置）
cargo test --workspace

# 编译检查全部 crates（含 Tauri v2）
cargo check --workspace

# Windows 构建 NSIS 离线安装包（需安装 tauri-cli v2）
cd crates/cwu-tauri && cargo tauri build
```
