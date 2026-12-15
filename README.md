# Mise Deck

> 用 **Rust + [GPUI Kit](https://gpui-kit.com)** 构建的本地 [mise](https://mise.jdx.dev) 桌面工作台。深色森林侧栏、暖纸色工作区、原生 GPU 渲染，不套 WebView；窗口、控件、输入、列表、对话框与通知全部由 GPUI Kit 组件驱动，图标取自 [Iconify](https://iconify.design) 的 **Solar** 双色 / 粗体套装与 **Simple Icons** 品牌库。

![Mise Deck 概览](docs/screenshots/overview.png)

## 它能做什么

- **概览** — 一屏看清 mise 版本、工具数量、已安装版本、磁盘占用、可更新项与最近操作；启用工具卡片可直接跳到管理页。
- **工具** — 列出所有已安装工具，按工具查看全部版本；标记「当前启用 / 最新安装」、显示每个版本的磁盘占用与工具安装路径（可点击打开目录），一键 **设为全局** 或 **卸载**。
- **版本库** — 搜索 `mise registry` 中的 1000+ 工具，查看远程可用版本（稳定版优先，最多显示最新 60 个），右侧内置版本搜索框实时过滤历史版本；在具体版本行直接 **安装 / 设为全局**。
- **配置** — 只读预览全局 `config.toml`（TOML 语法高亮）、配置来源、生效中的 `[settings]`；支持复制路径、在系统编辑器中打开、重新读取。
- **诊断** — 运行 `mise doctor`，用健康横幅汇总问题与提醒数量，并在独立卡片中逐条列出问题与提醒；终端风格输出完整报告，并解析数据 / 配置 / 缓存 / Shims 等目录（路径可点击跳转、可逐项复制）。
- **安全确认** — 卸载前弹出 GPUI Kit 确认对话框并展示将执行的 mise 命令；卸载当前启用版本时自动切换到下一个已安装版本；若是唯一版本，则从全局配置中移除工具。
- **实时反馈** — 所有 mise 调用异步执行，不阻塞 UI；右下角进度胶囊（旋转 Spinner）、标题栏刷新按钮 / 侧栏刷新项同步转为加载态、右上角 Notification、会话内操作记录；安装进行中胶囊带「取消安装」按钮可中止安装进程树。
- **一致的列表节奏** — 工具页与版本库左侧列表共用 64px 高的 `ListItem` 行（6px 间距），侧栏菜单项统一 28px（8px 间距、操作组带分隔线），徽章固定 22px 高，不再因图标、徽章或后缀产生高度漂移。
- **应用图标与系统集成** — 自绘调色刀徽章矢量图标（`assets/app-icon.svg`，无参考图角落水印）作为应用图标：编译期内嵌为 Windows 图标资源（ID 1），同时显示在窗口图标、任务栏按钮、Alt+Tab 与应用内标题栏品牌位；新增系统托盘图标（左键恢复并前置主窗口，右键菜单「显示 Mise Deck / 退出 Mise Deck」）。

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

- 唯一 UI 依赖是 `gpui-kit = "1.0.0"`，它统一提供 GPUI、平台层、Base Root、GPUI Component 与图标资源；不再单独依赖 `gpui` / `gpui_platform`。
- 发布版为 GUI 子系统，不会弹出控制台窗口；调用 `mise` 时使用 `CREATE_NO_WINDOW`，不会闪现终端。
- 图标、品牌 SVG 与 GPUI Kit 图标全部编译进可执行文件，`dist/mise-deck.exe` 可单独拷贝运行，但运行时仍需要本机 `mise`。
- `.cargo/config.toml` 配置了 rsproxy 稀疏镜像以加速依赖下载；如在其他网络环境，可删除该文件改用官方 crates.io。
- 环境变量：`MISE_BIN` 可指定 mise 可执行文件；`MISE_DECK_START_PAGE=overview|tools|discover|config|doctor` 可指定启动页（便于截图与调试）。

## GPUI Kit 重构说明

本次重构把原先手写的窗口装饰、导航、按钮、输入框、徽章、弹窗与 Toast 全部替换为 GPUI Kit / GPUI Component 的原生组件，同时保留 Mise Deck 的暖纸 + 森林绿视觉语言与领域布局。

| 界面部分 | 重构前 | 重构后（GPUI Kit） |
| --- | --- | --- |
| 应用入口 | `gpui_platform::application()` + 手写按键绑定 | `gpui::application().with_assets(AppAssets)` + `gpui::init(cx)` + `gpui::open_window(...)`（自动包裹 Base `Root`，挂载 Dialog / Notification / Tooltip 图层） |
| 窗口标题栏 | 自绘 44px 条 + 手动 `WindowControlArea` 按钮与 `on_click` | `gpui_component::TitleBar` + `TitleBar::window_options()`；左侧品牌块、面包屑与时间作为 `TitleBar` 子元素，最小化 / 最大化 / 关闭由组件按平台命中测试与绘制 |
| 侧栏导航 | 手写 `div` 列表、徽标、底部状态卡 | `Sidebar` + `SidebarMenu` + `SidebarMenuItem`（图标继承文字颜色、`active` 状态、`suffix` 徽章、`disable` 禁用）；深色主题映射自 `theme.sidebar*`，底部状态卡与快捷菜单保留自定义内容；刷新时用 `suffix` 挂旋转 `Spinner`，操作组用细分隔线隔开 |
| 列表行 | 手写 `div` + `hover` / 选中态 | 工具页与版本库的左栏行改为 GPUI Kit `ListItem`（`selected` / `hover` / 点击 / 无障碍语义），统一 `h(64px)`、`gap(6px)`、圆角 12 与 36px 品牌徽章 |
| 按钮 | 手写 `div` + hover/active 样式函数 | `Button::new(id)` 的 `primary()` / `outline()` / `success().outline()` / `danger().outline()` / `warning()` / `ghost()` 变体；图标使用 `Icon`；禁用由 `Disableable` 统一处理 |
| 输入框 | `src/input.rs`：手写 `EntityInputHandler`、选区、光标、IME、剪贴板（约 600 行） | `InputState::new(window, cx).placeholder(…)` + `Input::new(&state).prefix(…).cleanable(true).large()`；输入事件通过 `cx.subscribe` 监听 `InputEvent::Change` / `PressEnter` |
| 状态徽章 | 手写圆角 `div` 药丸 | `Tag::custom(bg, fg, border)` + `Sizable`，保留「当前启用 / 已安装 / 可更新 / 最新安装 / 后端」等自定义配色 |
| 卸载确认 | 自绘绝对定位遮罩 + 卡片 + 按钮 | `WindowExt::open_dialog` + `Dialog`（标题、正文、等宽命令提示、`DialogFooter`）+ `Button::danger()`；`window.close_dialog(cx)` 关闭；支持遮罩点击与 Esc |
| 操作通知 | 自绘 Toast + 手动 5.2 秒定时器 | `WindowExt::push_notification` + `Notification::success / error / info`（自动隐藏、图标、堆叠与进出动画）；异步回调先入队，在下一帧由 `Window::defer` 推出 |
| 加载 / 进度 | Lucide `loader-circle` 静态图标 | `Spinner` + 自有 Solar `loader-bold` 环形图标，用于右下角进度胶囊、启动加载页、版本库注册表 / 远程版本加载态；标题栏刷新按钮在刷新期间换成同尺寸 Spinner 方块，侧栏刷新项挂 `suffix` Spinner |
| 动效 | 无 | `Spinner` 使用 GPUI `Animation::new(..).repeat()` 连续旋转；注意 GPUI Kit 会读取系统「动画效果」并写入 `reduce_motion`，本应用在 `main.rs` 用 `set_reduce_motion_preference(Allow)` 让加载指示器始终转动（本机系统动画关闭时原本所有 Spinner 都被冻结为静态帧） |
| 主题 | 仅自定义调色板 | `Theme::change(ThemeMode::Light)` + `Theme::update` 将暖纸 / 森林 / 青柠调色板投影到 GPUI Component 的 `primary`、`secondary`、`danger`、`success`、`warning`、`sidebar`、`title_bar`、`overlay`、`radius`、字体等 token |
| 图标资源 | 只有自定义 `Assets`（Lucide 线框） | `AppAssets` 组合数据源：优先自有图标（[Iconify API](https://api.iconify.design) 的 Solar `bold-duotone` 导航图标、`bold` / `outline` 小尺寸动作图标、Simple Icons 80 个品牌），未命中时回退到 `gpui_kit::assets::Assets`，保证 `TitleBar` 等组件内置图标正常绘制 |

仍然保留为自定义 `div` 的部分都是有明确理由的领域展示：Hero 渐变卡、磁盘占用分段条、工具品牌徽章、TOML 语法高亮、终端输出面板、健康横幅与空状态。没有为了“用组件”而强行套用不合适的控件。

### 第二轮 UI 优化

- **rem 基准修正**：GPUI Kit 的 `h_7` / `p_2` / `gap_2` 按 rem 计算，之前把主题字号设为 14px 导致 `SidebarMenuItem` 被压成 24.5px 高、徽章几乎顶满整行。现恢复组件预期的 16px rem：侧栏行固定 28px、间距 8px，图标 18px，计数改为 20px 高的 `count_pill`。
- **容器间距补齐**：`Sidebar` 的顶层内容项之间没有间距，`诊断` 与 `发现并安装工具` 原本贴在一起；操作组现在自带 2px 上边距 + 10px 内边距 + 顶部分隔线。
- **列表统一**：工具页左栏（60px）与版本库左栏（58px）统一为 `ListItem` 64px 行高 + 6px 间距，名称 / 副标题 / 元信息使用固定行高，徽章统一 22px，`tool_badge` 统一 36px。
- **图标升级**：52 个界面图标资源改用 Solar 套装——侧栏 / 空状态用 `bold-duotone`，14–16px 动作图标改用 `bold` / `outline` 避免双色在小尺寸糊成色块；品牌图标从 13 个扩展到 80 个（node、bun、deno、rust、python、go、java、maven、uv、pnpm、yarn、npm、typescript、vite、next、astro、hugo、kotlin、swift、dart、flutter、scala、elixir、erlang、haskell、julia、lua、perl、r、ocaml、nim、crystal、gradle、terraform、opentofu、kubernetes、helm、podman、docker、ansible、vagrant、packer、googlecloud、flydotio、git、neovim、vim、helix、bash、zsh、cmake、llvm、gnu、nixos、sqlite、postgres、mysql、redis、mongodb、nginx、caddy、openssl、starship、just、make、task、bat、poetry 等）。
- **加载动画真正转起来**：排查确认系统 `SPI_GETCLIENTAREAANIMATION` 为关闭，GPUI Kit 的 `gpui_base::init` 把 `cx.reduce_motion` 设为 `true`，导致 `Spinner` 与所有动画只渲染静态帧；应用显式设置 `ReduceMotionPreference::Allow` 后，刷新胶囊 / 标题栏刷新按钮 / 侧栏刷新后缀 / 版本库远程版本加载的 Spinner 逐帧旋转（已用逐帧像素差验证）。

重构后的交互桥接：GPUI Component 的 `Button::on_click` / `Dialog` / `Notification` 回调签名是 `Fn(&ClickEvent, &mut Window, &mut App)`，而页面方法位于 `AppView` 上。`app.rs` 提供 `on_click_view(cx, |this, cx| …)` 把 `Entity<AppView>` 回调重新接入 `Context<AppView>`；对话框与通知通过 `pending_dialog` / `pending_toasts` 队列在渲染帧用 `Window::defer` 推出，因此异步后台任务无需持有 `Window`。

### 第三轮界面微调

- **去除多余提示**：删除「配置小贴士」卡片、配置只读预览说明、工具页底部 `reshim` 提示、版本库 Enter 定位 / `ls-remote` 耗时与截断提示、各区块副标题与空状态副说明、加载页副文案、进度胶囊「请稍候」以及侧栏底部标语，只保留状态与必要标签。
- **名称统一**：概览 hero 统计与区块标题的「活跃工具」统一改为「启用工具」。
- **卡片等宽**：概览启用工具网格改为等宽单元格（`flex-basis: 0` + `min-width: 0`，末尾单卡补占位单元格），修复 Rust 卡片因内容最小宽度被撑到 368px（其余列 354px）导致网格错位的问题；卡片内名称 / 版本统一单行省略，全部卡片尺寸一致。
- **磁盘占用卡优化**：分段条与图例改用同一组数据（占用最高的 3 个工具 + 聚合「其他」），使用区分度更高的专用配色；图例改为等宽两列并显示占比百分比，极小分段保留 4px 最小宽度可见，空状态不再伪造 0 B 图例。

### 第四轮：应用图标、托盘与任务栏

- **矢量图标**：参考设计（1080 方图）重绘为纯矢量 `assets/app-icon.svg`（圆角深青渐变底、金属银圆环、薄荷绿 `m`、橙色弧线、银色调色刀；移除参考图右下角「豆包 AI 生成」水印，并去掉底部银色托盘上杂乱的小刻度短线）。
- **多尺寸资源**：由 SVG 渲染 `assets/app-icon.png`（512px 预览 / 源光栅）与 `assets/app-icon.ico`（多档 PNG 压缩条目，见第五轮高清化）。
- **应用 / 任务栏图标**：`build.rs` 通过 `embed-resource` 将 `assets/app-icon.rc`（`1 ICON`）编入 exe；GPUI 的 Windows 后端会用资源 ID 1 作为窗口类图标，`src/tray.rs` 再以 `WM_SETICON` 设置高分大/小图标，并调用 `SetCurrentProcessExplicitAppUserModelID("Mise.Deck.Desktop.1")` 稳定任务栏分组。
- **系统托盘**：独立线程持有隐藏窗口与 Win32 消息循环，`Shell_NotifyIconW` 注册托盘图标与提示；左键 / 双击恢复并前置主窗口，右键弹出原生菜单（显示 Mise Deck / 退出 Mise Deck）；监听 `TaskbarCreated` 在 Explorer 重启后自动重建图标，应用退出时 `NIM_DELETE` 清理。
- **验证**：`WM_GETICON` 大/小图标句柄非空；任务栏按钮与托盘通知区显示新图标；左键恢复最小化窗口（`IsIconic` 1→0 且成为前台窗口）；右键菜单两项分别恢复窗口与退出（退出后进程结束且托盘图标消失）。

### 第五轮：图标高清化（小尺寸光学版）

- **发糊根因**：本机 96 DPI 下托盘请求 16px、任务栏 / Alt+Tab 请求 32px；直接把 1024 细节图（细描边、多层渐变、内阴影、细刀身）缩放成 16/32px 后细节坍缩成灰糊；标题栏此前把 512px PNG 交给 GPU 单次双线性缩到 24px（无 mipmap），同样产生混叠发虚。
- **小尺寸光学版**：新增 `assets/app-icon-small.svg`（32 单位网格重绘：加粗圆环 / `m` 笔画、放大橙弧、去掉刀与侧板等噪声，16–24px 托盘与标题栏用）与 `assets/app-icon-small-knife.svg`（32/40px 任务栏保留加粗调色刀轮廓）。
- **ICO 光学分档**：`assets/app-icon.ico` 现有 9 个条目：16/20/24 用无刀小版，32/40 用带刀小版，48/64/128/256 用完整细节版；每档由浏览器按目标 4× 渲染后盒式降采样，透明通道与边缘一致。
- **标题栏 1:1 像素**：新增 `app-icon-24/30/36/42/48/60/72.png`（同一小版 SVG 按目标物理像素渲染）；`AppView::new` 读取 `window.scale_factor()` 计算 `24×scale` 并选最接近的一档，`render_titlebar` 用 `gpui::img(format!("app-icon-{}.png", …))` 以 24px 显示，在 100%/125%/150%/175%/200% 缩放下均无需 GPU 缩放。
- **验证**：溢出托盘 16px 与任务栏 32px 截图放大核对，圆环 / `m` / 橙弧 / 刀身仍可分辨；标题栏 24px 截图放大轮廓清晰；`cargo check --quiet` 0 警告，`cargo build --release --quiet` 成功，测试 12 项通过。

### 第六轮：交互细节与路径跳转

- **手型光标**：GPUI Kit `Button` 默认仅 link/text 变体显示手型，`SidebarMenuItem`、`ListItem` 等也无指针样式；`widgets.rs` 所有按钮包装（启用态）、对话框按钮、侧栏导航 / 快捷菜单项补齐 `cursor_pointer`，自绘可点击卡片 / 路径保持手型。
- **更细的聚焦边框**：`theme.focus_ring = false` 关闭组件 3px 外扩聚焦光环，输入框聚焦只保留 1px 薄荷色边框（原 3px 半透明环 + 1px 边框显得过粗）。
- **新增取消安装**：`mise.rs` 为 `Install` 步骤启用可取消等待循环（80ms 轮询 `CANCEL_REQUESTED`），点击右下角进度胶囊内「取消安装」→ `taskkill /T /F` 结束安装进程树 → 胶囊变「正在取消安装…」→ 刷新真实状态、写入失败活动记录并弹出 info Notification「已取消安装」。其它只读命令不读取取消标志，避免误伤刷新/读取。
- **版本库版本搜索**：`fetch_remote_versions` 保留全部远程版本，右侧详情输入框改为版本搜索框（独立 `version_query`）：实时过滤全部远程版本（最多展示 60 条，标题显示「匹配 N / 共 total」），回车仅刷新搜索结果、不再触发安装；移除输入框旁「安装」按钮，安装仍通过具体版本行的「安装」按钮完成。工具页的手动版本安装输入保持不变。
- **路径展示与点击跳转**：`mise::reveal_path` 对目录直接打开、对文件用 `explorer /select,` 定位（`~` 展开到用户目录，路径未创建时回退到最近的已存在父目录）；工具页详情新增「安装路径」行（优先当前启用版本的 `install_path`，否则首个已安装版本），配置来源、配置页标题路径 / 配置来源列表、诊断系统信息中的目录、侧栏底部 mise 数据路径均支持点击跳转。
- **布局精简**：去掉侧栏「工作台」分组标题、标题栏品牌名下方 `LOCAL TOOLCHAIN` 副标题；概览页头去掉大标题仅显示日期，Hero 标题改为「Mise本地工具链」。
- **诊断问题 / 提醒分列**：新增 `parse_doctor_issues` 解析 `mise doctor` 的 `N warnings found:` / `N problems found:` 编号块（标题 + 缩进明细）并补单测；诊断页在健康横幅下并排展示「问题」「提醒」两张独立卡片，逐条编号列出标题与明细（明细最多 8 行、单行省略，其余提示见下方完整输出），零问题时呈薄荷绿空状态。
- **验证**：`cargo check --quiet` 0 警告，`cargo test --quiet` 12 passed；实测版本搜索输入 `22` + Enter 仅过滤列表不触发安装、聚焦输入框为 1px 细边框、手型光标覆盖侧栏与按钮、假 mise（安装时 sleep）触发「取消安装」后进程树被清理、胶囊恢复并记录「已取消安装」。

### 第七轮：标题栏品牌块与分割线微调

- **标题栏品牌块放大**：左上角品牌图标 24→30px（`titlebar_icon_px` 的 DPI 目标改为 30×scale，按档选 `app-icon-30…60.png` 1:1 显示），`mise deck` 字号 14→16px、行高 18→20px，图标与文字间距 9→10px。
- **分割线柔和**：标题栏底边改用透明暖色（压到几乎与画布同色，只留一丝分界）；`SIDEBAR_BORDER` 从 `0x1C2A25` 调为 `0x121A17`（侧栏操作组分隔线与底部状态卡描边同步变淡）；`widgets::hairline()` 改用 `theme::hairline()`（0x8C8375 @8% 透明），配置页与版本库的卡内分割线不再突出。

### 第八轮：标题栏加高、单实例与亮暗主题

- **标题栏整体加高**：`TITLEBAR_HEIGHT = 46px` 通过 `TitleBar::h(...)` 覆盖组件默认 34px；左侧品牌块与右侧面包屑同步加高，品牌图标 30px / 文字 16px 居中。分割线进一步压淡：`title_bar_border` alpha 0.015、`SIDEBAR_BORDER` `0x121A17`、`theme::hairline()` alpha 0.08。
- **单实例**：`tray::acquire_single_instance()` 创建命名互斥量 `Local\\MiseDeck.SingleInstance`；已有实例时 `ShowWindow(SW_RESTORE)` + `SetForegroundWindow` 唤回其主窗口并退出新进程。`main` 在初始化前调用。
- **亮 / 暗主题切换**：`theme::is_dark()` / `set_dark()` + 可重复调用的 `init_kit_theme`，全部 `theme::*` 调色板函数据此取暗色值；标题栏右侧时钟前新增 `theme-toggle` 月亮/太阳按钮（新增 `sun.svg` / `moon.svg`），暗色 token 覆盖背景、卡片、文字、边框、主按钮等。
- **诊断页布局**：终端输出滚动区改用与配置页代码块相同的算法（`(config_text 行数 + 1) * 23 + 22`，clamp 236–506px）并内部滚动；代码块与系统信息 / 常用维护命令在上，「问题」「提醒」卡片移到下面。
- **代码块黑色边角**：`config-code-scroll` 与 `doctor-console-scroll` 补 `rounded_bl/rounded_br(18px)`，圆角贴合卡片外形。
- **搜索图标**：`assets/icons/search.svg` 由 Solar `magnifer-bold`（实心团）换为 `magnifer-outline`（空心放大镜，fill-rule evenodd）。

### 第九轮：按反馈收尾

- **品牌图标带入调色刀**：`app-icon-24…72.png` 由 `app-icon-small-knife.svg` 按 4× 渲染 + 盒式降采样重制，标题栏品牌块显示带刀的图标；标题栏底边不再走全局 border（`title_bar_border` 置透明），左品牌块单独用 1px `SIDEBAR_BORDER`（`0x121A17`）暗柔线。
- **工具页**：移除「安装其他版本」卡片（含手动版本输入框与安装按钮）及对应的 `manual_version_input` / `can_install_manual` 参数。
- **配置页代码块固定高度**：`CONFIG_CODE_BLOCK_HEIGHT = 374px`（配置来源 180 + 间距 14 + 生效中的设置 180），内部 `config-code-scroll` `flex_1` 滚动。
- **诊断页代码块固定高度**：`DOCTOR_CONSOLE_HEIGHT = 725px`（系统信息 386 + 间距 14 + 常用维护命令 325），内部 `doctor-console-scroll` `flex_1` 滚动；问题 / 提醒仍在下方。
- **概览页头**：改用 `page_header("概览", "12月15日 · 周二 · 更新于 HH:MM:SS", 右侧刷新/发现工具)`，与其他页面一致。
- **主题切换修复**：切换按钮使用 GPUI Kit `Button`（`ghost`，24px）；主题偏好落盘 `%LOCALAPPDATA%/mise-deck/theme.txt`，启动时 `load_theme_preference()` 恢复。

### 第十轮：细节收尾

- **左上分割线**：品牌块底部用 `h(TITLEBAR_HEIGHT + 1px)` 覆盖 TitleBar 内容区底部露出的画布底色，1px `SIDEBAR_BORDER` 暗柔线不再有白色断缝。
- **主题切换**：`Button::new("theme-toggle").ghost()` 缩到 24px；加 `on_mouse_down` 的 `window.prevent_default() + cx.stop_propagation()`，阻止 TitleBar 窗口拖动监听吞掉点击（PostMessage 按下+移动+松开验证可切换）。
- **去掉标题栏更新时间**：`render_titlebar` 里的 clock + `更新于 …` 整个删除。
- **去掉概览卡片 M 水印**：删除 hero 右下角 184px `m` 字形装饰。
- **配置页再加高**：右侧两张卡固定 180px，`CONFIG_CODE_BLOCK_HEIGHT = 374px`（再增 100px）；**滚动条**：`config-code-scroll` / `doctor-console-scroll` 改用 `overflow_y_scrollbar()`，并 `theme.scrollbar_mode = ScrollbarMode::Always` 常显；滚轮实测可滚动。
- **诊断溢出提示**：问题 / 提醒的省略提示从「见下方完整输出」改为「… 另有 N 行，见上方 mise doctor 完整输出」（完整输出已移到它们上方）。

### 第十一轮：亮色诊断代码块、分割线与暗色 hover

- **亮色诊断代码块**：滚动条轨道 `theme.scrollbar` 改为透明（代码块是深色底，亮色主题下原白色轨道成一条亮带）；`scrollbar_thumb` 保持浅色可见。
- **左侧分割线**：`SIDEBAR_BORDER` 从 `0x121A17` 调回 `0x1B2722`，比上一版稍明显。
- **暗色 hover**：新增 `theme::hover_surface()`（暗色 0x263B32 / 亮色 SURFACE_SUNK）；概览卡片 hover、添加工具卡 hover 按主题切换暗色底与边框；`list_hover` / `table_hover` / `button_hover` 暗色值提亮到 0x263B32，`accent` 暗色提亮到 0x1E3D32（ghost 按钮 hover 更明显）；医生页 copy 按钮、版本库版本行 hover 改用 `hover_surface()`。

### 第十二轮：升级取消、加载图标与诊断代码块

- **升级可取消**：`Operation::Upgrade` 与 `Install` 一样走可取消等待循环（80ms 轮询 `CANCEL_REQUESTED`）；进度胶囊按钮文案按任务显示「取消升级 / 取消安装」，取消提示统一为「已取消」。
- **加载页图标**：首次读取 mise 的 loading 页由「m」字块改为 `gpui::img("app-icon-72.png")`，使用应用图标。
- **诊断代码块顶部**：最终改为给终端 header 加 `rounded_tl/rounded_tr(18px)`（原来方角叠在圆角外，像顶部重复渲染）；滚动区保持 `overflow_y_scrollbar()`（Scrollable），鼠标滚轮正常。
- **暗色 hover 继续打磨**：沿用 `hover_surface` / 主题 hover token；本轮延续上一轮的暗色 hover 颜色并补充滚动条与 hover 底色一致性。

### 第十三轮：加载图标、暗色亮度与滚动回归

- **加载页图标放大**：首次读取 mise 的 loading 页改用 `app-icon.png` 的 96px 图标（原 64px 任偏小）。
- **暗色太亮**：暗色 `theme.primary` 从 lime 改为低亮度墨绿 0x264438（hover 0x305849 / active 0x1E382E / fg 0xF2FAF6），右上角主按钮不再刺眼；`theme::ink()` 恢复固定深墨（busy pill 暗色不再变亮白）。
- **滚动回归**：回退到 `overflow_y_scrollbar()`（上一轮 ScrollHandle 方案滚轮不滚）。
- **顶部重影**：终端 header 补 `rounded_tl/tr(18px)`。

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
