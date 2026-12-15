# Mise Deck 设计说明

## 它是如何操作 mise 的

工作台不直接改写 mise 的配置，所有变更都交给 mise CLI 完成；配置页只做只读展示。

| 界面动作 | 实际执行命令 |
| --- | --- |
| 读取环境快照 | `mise ls --json`、`mise outdated --json`、`mise config ls --json`、`mise settings ls --json`、`mise doctor`、`mise --version` |
| 加载工具注册表 | `mise registry` |
| 查看远程版本 | `mise ls-remote <tool>` |
| 安装版本 | `mise --yes --quiet install <tool>@<version>` |
| 设为全局 | `mise --yes --quiet use --global <tool>@<version>` |
| 卸载非启用版本 | `mise --yes --quiet uninstall <tool>@<version>` |
| 卸载启用中的版本（还有其他版本） | `mise --yes --quiet use --global <tool>@<next>`，随后 `mise --yes --quiet uninstall <tool>@<version>` |
| 移除唯一且启用中的版本 | `mise --yes --quiet unuse --global <tool>`（mise 会同时清理不再被引用的安装） |
| 升级工具 | `mise --yes --quiet upgrade <tool>`（保留配置中的版本范围） |

超时策略：读取类命令 25–45 秒，`ls-remote` 90 秒，变更类命令 300 秒。超时或进程被中断时，界面会展示错误 Notification 并刷新真实状态。手动刷新（概览 / 工具 / 配置 / 诊断的刷新按钮或侧栏「刷新本地环境」）也走同一忙碌态，胶囊固定在窗口右下角，避免遮挡右上角页面按钮与 Notification。

## 项目结构

```text
.
├── Cargo.toml / Cargo.lock      # UI 依赖：gpui-kit 1.0.0；Windows 集成：windows-sys 0.61
├── build.rs                     # Windows 图标资源编译（embed-resource）
├── .cargo/config.toml           # rsproxy 稀疏镜像
├── assets/
│   ├── app-icon.svg             # 应用图标矢量源文件（1024 视图框，完整细节，无水印）
│   ├── app-icon-small.svg       # 小尺寸光学版（32 视图框，加粗笔画，无刀，托盘 16–24 / 标题栏）
│   ├── app-icon-small-knife.svg # 小尺寸带刀版（32 视图框，任务栏 / Alt+Tab 32–40）
│   ├── app-icon-24…72.png       # 标题栏 DPI 匹配光栅（24/30/36/42/48/60/72，按 scale 选用 1:1 显示）
│   ├── app-icon.png             # 512px 光栅预览
│   ├── app-icon.ico             # 九档 Windows 图标（16/20/24 小版、32/40 带刀小版、48/64/128/256 完整版）
│   ├── app-icon.rc              # 图标资源配置（资源 ID 1）
│   ├── icons/                   # Solar 图标（Iconify 获取：bold / bold-duotone / outline）
│   └── brands/                  # Simple Icons 品牌图标 80 个（Iconify 获取，CC0）
├── docs/screenshots/            # GPUI Kit 重构后的实际运行截图
├── src/
│   ├── main.rs                  # gpui-kit 入口：init、Allow 动效偏好、主题投影、TitleBar 窗口选项、open_window
│   ├── app.rs                   # 根状态、异步任务、操作编排、TitleBar / Sidebar / Dialog / Notification
│   ├── mise.rs                  # mise CLI 封装、JSON 解析、版本排序、目录统计与单元测试
│   ├── tray.rs                  # 系统托盘（Shell_NotifyIconW）、窗口大/小图标、AppUserModelID
│   ├── assets.rs                # AppAssets：自有资源 + gpui-kit 图标回退
│   ├── theme.rs                 # 调色板 + Theme::update 投影到 GPUI Component token
│   ├── widgets.rs               # Button / Tag / ListItem / Spinner / Icon 薄封装、统一行高常量、品牌映射表
│   └── pages/
│       ├── overview.rs
│       ├── tools.rs
│       ├── discover.rs
│       ├── config.rs
│       └── doctor.rs
└── dist/mise-deck.exe           # Windows 发布版可执行文件
```

原先的 `src/input.rs`、手绘标题栏与自绘 Toast / Modal 已删除。

## 设计说明

- **配色**：暖纸色画布 `#F3F0E8` + 深森林侧栏 `#0B1311` + 薄荷绿 `#1FA56C` / 青柠 `#C2F56D`，呼应 mise 的品牌绿；同一套颜色通过 `Theme::update` 注入 GPUI Component，组件与自定义表面没有色差。
- **字体**：Windows 使用 `Microsoft YaHei UI`（界面）、`Cascadia Mono`（版本号 / 路径 / 代码）、`Segoe UI`（大号数字）；macOS / Linux 设有回退字体名。
- **标题栏**：`TitleBar` 高 34px；左侧 236px 深色品牌区与侧栏同宽，右侧为暖纸色面包屑 / 更新时间，窗口控制按钮由组件绘制在右上角。
- **侧栏**：`Sidebar` 宽 236px、不可折叠（`SidebarCollapsible::None`）；主菜单 5 项 + 顶部细分隔线 + 快捷操作菜单 2 项；行高 28px、间距 8px、左右内边距 10px，图标 18px，计数徽章 20px；底部状态卡展示 mise 版本、工具计数、更新数与数据目录。
- **组件尺寸**：主题 `font_size = 16px` 作为 GPUI Kit 的 rem 基准（同时决定 `SidebarMenuItem` 行高与 Input / Dialog 等组件尺寸），主按钮仍用绝对高度（44/38/36/32px）与显式字号（12–12.5px）；左侧工具 / 版本库列表固定 64px 行高、6px 间距。
- **图标策略**：侧栏与空状态用 Solar `bold-duotone`（双色层次），14–16px 动作图标用 `bold` / `outline` 保证清晰；品牌徽章为「单色 Simple Icons 字形 + GPUI SVG alpha mask 着色」的彩色软底方块，保证不同品牌调性统一。应用图标独立为彩色矢量 `assets/app-icon.svg`，另有面向 16–40px 的光学小尺寸矢量 `assets/app-icon-small*.svg`（粗笔画、去细节）；标题栏按窗口缩放选用 `app-icon-{px}.png`（`gpui::img(...)`）以 1:1 像素显示并保留彩色渐变与金属质感（GPUI `svg()` 仅支持单色着色）。
- **系统集成**：图标以资源 ID 1 内嵌 exe，GPUI Windows 后端默认加载为窗口类图标；`tray.rs` 额外用 `WM_SETICON` 设置高分大/小图标并管理托盘图标的生命周期（含 Explorer 重启后的 `TaskbarCreated` 重建）。
- **异步模型**：所有阻塞的 `std::process::Command` 与目录扫描都放在 GPUI 后台执行器里；子进程 stdout/stderr 由独立线程持续读取，避免管道写满死锁。
- **动效策略**：加载 Spinner 属于功能性进度反馈，应用显式选择 `ReduceMotionPreference::Allow`；否则系统关闭「动画效果」时 GPUI Kit 会把 `reduce_motion` 置真，所有 `Spinner` 都停在起始帧。
- **版本排序**：稳定版整体排在预发布版之前，各自内部按数字段自然倒序；`1.0.0-rc.10` 排在 `1.0.0-rc.2` 之前。注册表热点搜索优先精确匹配、其次前缀匹配。

## 测试与验证

自动化检查：

```text
cargo check          # 0 warnings
cargo test           # 12 passed, 0 failed
```

单元测试覆盖：`mise ls --json` 解析与分组、`mise outdated --json`、`mise registry`、远程版本排序（稳定版 / 预发布 / 构建元数据 / 字母数字混合）、字节格式化、`mise doctor` 字段解析、配置与设置解析、工具版本校验、ANSI 清理、路径与文本截断。

第二轮 UI 优化验证（Windows 11 x64，mise 2026.11.13，真实鼠标事件 + 逐帧截图对比）：

- **侧栏行高一致**：逐像素测量导航图标中心为 `88 / 124 / 160 / 196 / 232`（36px 节奏，行高 28px），分隔线后操作组为 `273 / 309`，`SidebarMenuItem` 不再出现 24.5px 的压缩行。
- **左侧列表一致**：工具页与版本库左栏行均为 64px 高、6px 间距，`ListItem` 选中态与悬停态正常，徽章固定 22px，名称 / 副标题 / 右侧元信息垂直居中且不随内容换行。
- **加载动画**：系统 `SPI_GETCLIENTAREAANIMATION = false` 时 Spinner 原本静止；设置 `Allow` 后，刷新期间右下角胶囊、标题栏刷新按钮、侧栏刷新项的区域逐帧像素差约 90–120 px，版本库 `ls-remote` 加载区域逐帧差约 140 px，加载结束后归零。
- **视觉回归**：五个页面与卸载确认对话框、错误 Notification 均重新截图核对；配置页代码预览高度收紧为「行数 + 1」行，去掉了底部大块留白；版本库占位符与底部说明缩短后不再截断或孤字换行。
- **环境**：本轮只执行了只读刷新与一次非法版本号校验（`22 1`），未安装 / 卸载 / 切换任何工具，`config.toml` 保持原样（`node = "20.19.1"`）；测试结束进程已退出。

GPUI Kit 重构后的真实桌面交互验证（Windows 11 x64，mise 2026.11.13，通过 Win32 消息驱动并逐页截图核对）：

- **启动与窗口**：`gpui::init` + `Theme::update` + `gpui::open_window` 正常启动；`TitleBar`、`Sidebar` 与五个页面渲染正确，侧栏导航切换全部可用。使用真实鼠标事件点击 `TitleBar` 右上角控件：最小化、最大化与关闭均生效，关闭后进程正常退出。
- **输入与搜索**：在版本库 `Input` 中输入 `ripgrep`，内容、聚焦绿环、清除按钮与实时筛选正常；按 Enter 触发 `InputEvent::PressEnter` 定位到工具并加载远程版本（76 个，显示最新 60 个，稳定版在前）。
- **安装全流程**：通过界面安装 `go@1.27.5`（79.1 MB 压缩包）；按钮变为禁用态，显示带 `Spinner` 的深色进度胶囊；完成后弹出成功 `Notification`，列表与侧栏计数更新为 6 个工具。
- **设为全局**：在工具页点击 `设为全局`，`config.toml` 新增 `go = "1.27.5"`，页面来源变为全局配置，并弹出成功通知。
- **确认对话框（唯一启用版本）**：点击 Go 的 `卸载` 弹出 GPUI Kit `Dialog`「移除 go？」，展示 `$ mise unuse --global go`；点击「移除并卸载」后执行 `mise unuse --global go`（清理 Go 文件约 2 分钟，期间进度胶囊持续显示），完成后 `go` 从配置与已安装列表移除、选中项回退到 `bun`，环境恢复为 5 个工具。此前同版本对话框还验证了「取消」与遮罩点击关闭。
- **取消路径**：对 `bun` 打开「移除 bun？」确认框后点击「取消」，窗口关闭且未产生任何变更。
- **全局版本切换**：在工具页通过 `设为全局` 把 Node 切到 `22.23.2`，再切回 `20.19.1`；`config.toml` 同步变化并恢复，概览「最近操作」记录两条成功操作并弹出完成通知。
- **错误通知**：在安装其他版本输入框键入非法版本 `22 1` 并点击安装，前置校验拦截并弹出 `Notification::error`「无法安装」。
- **环境恢复**：所有测试结束后原始配置保持原样（`node = "20.19.1"`、无 `go` 配置项），误装的 Go 安装目录已由 mise 清理。

未在真实环境执行的部分：**升级按钮**调用的 `mise upgrade <tool>` 未实际点击，因为当前只有 Java / Rust 有更新，会下载数百 MB 的 SDK；**复制路径 / 复制诊断报告**使用 GPUI 剪贴板 API，**在编辑器中打开**使用 `open` crate（自动化环境未实际拉起编辑器）。这些路径代码简单，但未纳入上面的实测清单。
