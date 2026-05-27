# 使用说明（USAGE）

快速上手：

1. 克隆仓库并进入目录：

```bash
git clone <your-repo-url>
cd go_game
```

2. 运行应用（需 Rust 工具链）：

```bash
cargo run
```

3. 运行测试：

```bash
cargo test
```

常见问题：

- 如果运行时出现 GPU/驱动问题，尝试切换 `eframe` 渲染后端或更新显卡驱动。
- 如果找不到系统字体，可设置 `SYSTEM_FONT_PATH` 环境变量指向字体文件。

开发指导：

- GUI 代码在 `src/gui/` 下（分为 `mod.rs`, `panels.rs`, `helpers.rs`, `board.rs`, `event.rs`）。
- 核心棋谱逻辑在 `src/record.rs` 与 `src/sgf/`。

联系方式：在提交 issue 时描述复现步骤、日志与环境信息（操作系统、Rust 版本、是否启用 GPU）。
