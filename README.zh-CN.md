# Smooth 中文汉化版

[fursonek/smooth](https://github.com/fursonek/smooth) 的中文汉化 fork，基于 v0.5.0。

## 这是什么

Smooth 是一个用 Rust 编写的 Windows 11 桌面 Shell——浮动玻璃栏替代任务栏、开始菜单、Alt+Tab 和快速设置。本 fork 在原版基础上增加了**中文界面**支持，并修复了游戏全屏退出后软件不恢复的问题。

## 相比原版多了什么

- **中文界面**：503 条翻译，覆盖全部界面文本（设置、菜单、通知、日期、天气等）
- **多语言架构**：将原版"波兰语开关"泛化为多语言支持（English / Polski / 中文），设置页可选
- **自动检测**：系统 locale 为中文时自动使用中文界面
- **游戏恢复修复**：游戏退出全屏/窗口后 2 秒内自动恢复栏和键盘钩子（原版可能因窗口列表陈旧而卡住）

## 构建

需要 Rust 和 MSVC 构建工具：

```bash
cargo build --release
```

产物在 `target/release/smooth.exe`（约 3.4 MB，单文件）。

国内构建可加镜像加速（项目根目录 `.cargo/config.toml`）：

```toml
[source.crates-io]
replace-with = "ustc-sparse"

[source.ustc-sparse]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
```

## 使用

```
smooth.exe --try        # 试用模式，在任务栏旁边运行，不接管按键
smooth.exe              # 正式接管
smooth.exe --install    # 安装到程序目录并创建快捷方式
smooth.exe --restore    # 恢复 Windows 任务栏
```

设置 → 基本 → 语言，选择"中文"。

## 许可

原项目采用 [GPL-3.0](LICENSE)，本 fork 同样遵循。`motion`、`shapes`、`compose` 三个 crate 可按 MIT 或 Apache 2.0 使用。

Smooth 是独立项目，与 Microsoft 无关。Windows 是 Microsoft 的商标。
