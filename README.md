# 春戊客户端 (cwu) - 原版源码工程

本项目为春戊客户端 (版本 2.8.8) 的原版源码工程，由 Studio SEVENTEEN 开发维护。

## 目录结构

```
.
├── background.js       # 主进程核心源码 (Node.js + Electron)
├── preload.js          # 预加载与安全隔离脚本
├── package.json        # 项目配置与依赖说明
├── index.html          # 主程序入口页面
├── hover.html          # 悬浮挂件入口页面
├── toolpage.html       # 内置独立小工具入口页面
├── update.html         # 客户端更新提示页面
├── cwu.ico             # 客户端图标
├── css/                # 样式静态资源
├── js/                 # 渲染进程前端 Bundle 模块
├── img/                # 界面图标与图片素材
├── fonts/              # 字体资源
├── extra/              # 辅助可执行程序 (壁纸切换器、更新器等)
└── ui/                 # 校园网设计原型与 Python 命令行工具
```

## 快速运行与开发

### 1. 安装依赖

```bash
npm install
```

### 2. 启动客户端

```bash
npm start
```

### 3. 打包生成 app.asar

```bash
npm run pack
```
