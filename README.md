# DevStore · 开发者应用商店

一个用 **Tauri 2 + React + TypeScript** 构建的 Windows 桌面「应用商店」，用来集中管理你发布在 **GitHub Releases** 上的软件。

> 面向场景：你的每个 App 都以 GitHub Release 形式发布（`.exe` / `.msi` 安装包 + `latest.json`）。DevStore 把它们聚合成一个商店：浏览、搜索、检查更新、下载并静默安装、安装后自动启动。

## 功能

- **自动发现 + 手动维护仓库清单**：从指定 GitHub 用户/组织下发现带 Release 的公开仓库，也可手动增删 `owner/repo`。
- **应用库 / 搜索**：卡片式应用列表，支持按名称、描述、仓库搜索。
- **应用详情**：版本信息、安装包清单（exe/msi + 大小）、更新说明、完整版本历史。
- **检查更新**：对比本地已安装版本与最新 Release，更新页聚合所有可更新应用，支持「全部更新」。
- **下载 + 静默安装 + 自动启动**：默认下载 `exe`（NSIS），以 `/S` 静默安装（msi 用 `msiexec /qn`），安装完成后按设置自动启动。
- **本地缓存**：Release 元数据缓存 30 分钟，减少 GitHub 请求（未登录限流 60 次/小时）。

## 技术栈

| 层 | 选型 |
|---|---|
| 桌面框架 | Tauri 2（Rust 后端 + WebView2） |
| 前端 | React 18 + TypeScript + Vite 5 |
| 样式 | 原生 CSS（沿用原型设计，深色侧栏 + 浅色内容 + 紫靛主色） |
| 网络 | reqwest（rustls，流式下载 + 进度事件） |
| 存储 | 本地 JSON（`%APPDATA%\com.devstore.app\` 下 config.json / installed.json / cache/） |

## 目录结构

```
devstore/
├─ prototype/              # 早期高保真原型（HTML + PNG）
├─ src/                    # React 前端
│  ├─ App.tsx              # 路由与全局状态
│  ├─ api.ts               # invoke 封装
│  ├─ types.ts             # 与后端一致的类型
│  ├─ ui.tsx               # 图标/格式化/展示名工具
│  ├─ styles.css           # 主样式（由原型样式适配）
│  ├─ extra.css            # 应用补充样式
│  └─ components/          # Sidebar / Library / Detail / Updates / Settings / Toasts
├─ src-tauri/
│  ├─ src/
│  │  ├─ lib.rs            # 命令注册与业务编排
│  │  ├─ config.rs         # 配置/已安装记录读写
│  │  ├─ github.rs         # GitHub REST + 缓存 + 版本比较
│  │  └─ installer.rs      # 下载/静默安装/启动/定位 exe
│  ├─ tauri.conf.json
│  └─ Cargo.toml
└─ package.json
```

## 开发与构建

前置：Node 18+、Rust（stable-x86_64-pc-windows-msvc）、Visual Studio Build Tools（C++ 生成工具）、WebView2（Win10/11 通常已内置）。

```bash
# 安装依赖
npm install

# 前端单独构建（验证）
npm run build

# 开发模式（热更新，弹出 Tauri 窗口）
npm run app:dev

# 打包 Windows 安装包（NSIS）
npm run app:build
# 产物：src-tauri/target/release/bundle/nsis/DevStore_0.1.0_x64-setup.exe
```

## 关键实现说明

- **进程命令**：`get_config` / `save_config` / `discover_repos` / `list_apps` / `get_app_detail` / `download_install` / `launch_app` / `open_download_dir` / `open_url`。
- **下载进度**：后端通过 `download-progress` 事件推送 `{ fullName, downloaded, total, percent, done }`，前端实时显示进度条。
- **静默安装**：`exe` 使用 NSIS 的 `/S`；`msi` 使用 `msiexec /i <path> /qn /norestart`。
- **安装后定位并启动**：在 `%LOCALAPPDATA%`、`%LOCALAPPDATA%\Programs`、`Program Files` 等目录按应用名归一化匹配查找主程序 exe（排除 uninstall/setup/update），并启动。

## 已知限制

- GitHub 未认证接口限流 60 次/小时；自动发现会逐仓库检查 Release，仓库多时注意触发限流（已做 30 分钟缓存）。
- 「安装后自动启动」依赖按目录名匹配定位 exe，极少数安装包安装目录命名与应用名差异过大时可能定位不到（不影响安装本身，可在详情页手动「打开」）。
- 目前仅打包 Windows（NSIS / currentUser 安装模式）。
