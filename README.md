# Mise Deck

> 用 **Rust + [GPUI Kit](https://gpui-kit.com)** 构建的本地 [mise](https://mise.jdx.dev) 桌面工作台。深色森林侧栏、暖纸色工作区、原生 GPU 渲染，不套 WebView；窗口、控件、输入、列表、对话框与通知全部由 GPUI Kit 组件驱动，图标取自 [Iconify](https://iconify.design) 的 **Solar** 双色 / 粗体套装与 **Simple Icons** 品牌库。

![Mise Deck 概览](docs/screenshots/overview.png)

## 项目简介

Mise Deck 是一个原生桌面应用，用来集中管理本机的 mise 工具链：一屏查看环境状况，管理已安装的工具与版本，搜索并安装版本库中的工具，只读预览配置，并运行 mise 诊断。

## 主要功能

- **概览** — 一屏看清 mise 版本、工具数量、已安装版本、磁盘占用、可更新项与最近操作；启用工具卡片可直接跳到管理页。
- **工具** — 列出所有已安装工具，按工具查看全部版本；标记「当前启用 / 最新安装」、显示每个版本的磁盘占用与工具安装路径（可点击打开目录），一键 **设为全局** 或 **卸载**。
- **版本库** — 搜索 `mise registry` 中的 1000+ 工具，查看远程可用版本（稳定版优先，最多显示最新 60 个），右侧内置版本搜索框实时过滤历史版本；在具体版本行直接 **安装 / 设为全局**。
- **配置** — 只读预览全局 `config.toml`（TOML 语法高亮）、配置来源、生效中的 `[settings]`；支持复制路径、在系统编辑器中打开、重新读取。
- **诊断** — 运行 `mise doctor`，用健康横幅汇总问题与提醒数量，并在独立卡片中逐条列出问题与提醒；终端风格输出完整报告，并解析数据 / 配置 / 缓存 / Shims 等目录（路径可点击跳转、可逐项复制）。
- **安全确认** — 卸载前弹出 GPUI Kit 确认对话框并展示将执行的 mise 命令；卸载当前启用版本时自动切换到下一个已安装版本；若是唯一版本，则从全局配置中移除工具。
- **实时反馈** — 所有 mise 调用异步执行，不阻塞 UI；右下角进度胶囊（旋转 Spinner）、标题栏刷新按钮 / 侧栏刷新项同步转为加载态、右上角 Notification、会话内操作记录；安装与升级进行中胶囊可点击「取消安装 / 取消升级」中止。
- **系统集成** — 应用图标、系统托盘与单实例运行；支持亮 / 暗主题切换。

## 界面截图

| 工具管理 | 版本库 |
| --- | --- |
| ![工具](docs/screenshots/tools.png) | ![版本库](docs/screenshots/discover.png) |
| **配置** | **诊断** |
| ![配置](docs/screenshots/config.png) | ![诊断](docs/screenshots/doctor.png) |

卸载确认对话框（GPUI Kit `Dialog`）：

![卸载确认](docs/screenshots/uninstall.png)

## 快速开始

前置条件：

- Rust stable（使用 edition 2024；开发时 `rustc 1.100.0`）
- `mise` 已安装并位于 `PATH` 中（开发时 `mise 2026.11.13`，Windows x64）
- Windows 10/11（DirectX 11）；macOS / Linux 预留了字体回退但未在本机实测

```bash
# 开发运行
cargo run

# 发布构建
cargo build --release
./target/release/mise-deck.exe      # Windows
# 也可直接运行复制好的发布版
./dist/mise-deck.exe
```

说明：

- 唯一 UI 依赖是 `gpui-kit = "1.0.0"`，它统一提供 GPUI、平台层、Base Root、GPUI Component 与图标资源。
- 发布版为 GUI 子系统，不会弹出控制台窗口；调用 `mise` 时使用 `CREATE_NO_WINDOW`，不会闪现终端。
- 图标、品牌 SVG 与 GPUI Kit 图标全部编译进可执行文件，`dist/mise-deck.exe` 可单独拷贝运行，运行时仍需要本机 `mise`。
- `.cargo/config.toml` 配置了 rsproxy 稀疏镜像以加速依赖下载；如在其他网络环境，可删除该文件改用官方 crates.io。
- 环境变量：`MISE_BIN` 可指定 mise 可执行文件；`MISE_DECK_START_PAGE=overview|tools|discover|config|doctor` 可指定启动页（便于截图与调试）。

更多文档：

- [设计说明](docs/DESIGN.md) — 操作映射、项目结构、设计说明与测试验证
- 修改记录见本地 `docs/CHANGELOG.md`（不随仓库提交）

## 已知限制

- 仅管理全局配置与已安装工具；暂不支持编辑项目级 `mise.toml` 或 trust 管理。
- 安装任务可在右下角进度胶囊点击「取消安装」中止，升级可点击「取消升级」中止（`taskkill /T /F` 结束 mise 进程树并刷新状态）；卸载 / `mise unuse` 触发的 prune 等其它长任务仍不能中途取消，只能等待完成、失败或 5 分钟超时；进度为不确定态胶囊，不展示实时下载百分比。
- `mise ls-remote` 的耗时取决于网络与后端；Python 等工具首次查询可能接近 40 秒，界面会保持加载态，可随时改选其他工具（旧请求结果会被丢弃）。
- 配置页为只读预览，编辑需借助系统编辑器保存后点击刷新。
- 依赖 `gpui-kit 1.0.0` / `gpui-component 1.0.0` 的 1.x API；后续升级需重新核对主题字段与组件接口。
- 已在 Windows 11 上完整验证；macOS / Linux 未实际编译运行。

## 图标许可与来源

- 界面图标：[Solar Icon Set](https://icon-sets.iconify.design/solar/)（480 Design，CC BY 4.0），通过 [Iconify API](https://api.iconify.design) 获取：`bold-duotone` 用于侧栏 / 空状态，`bold` / `outline` 用于小尺寸动作图标。
- 应用图标：依据用户提供的参考设计重绘的原创矢量 SVG（`assets/app-icon.svg` 与两份小尺寸光学版 `assets/app-icon-small*.svg`，已去除原图水印与托盘刻度短线），由应用自身渲染为 PNG / ICO，不依赖外部图标库。
- 工具品牌图标：[Simple Icons](https://simpleicons.org)（CC0 1.0），同样经 Iconify API 获取 80 个品牌 SVG，内嵌在 `assets/brands/`。
- GPUI Kit 组件内置图标：[Lucide](https://lucide.dev)（ISC License），由 `gpui_kit::assets::Assets` 提供，用于 `TitleBar` 等组件内部。
- 图标网站推荐：界面图标优先用 [Iconify](https://iconify.design)（聚合 Solar / Phosphor / Tabler / Hugeicons 等 200+ 套，可用 `https://api.iconify.design/<prefix>/<name>.svg` 直接拉取单色 SVG）；品牌 Logo 用 [SVGL](https://svgl.app)（彩色）或 Simple Icons（单色）。GPUI 的 `svg()` 以 alpha mask 方式着色，单色 SVG 才能正确随主题着色，彩色 SVG 会被压成单色，因此品牌图标选择了单色 Simple Icons + 软彩色底块。

## 许可证

本项目基于 [MIT](LICENSE) 许可证开源。
