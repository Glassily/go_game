# Go Game - 围棋 SGF 编辑器

一个使用 Rust 编写的围棋棋谱编辑器，支持 SGF 格式的解析、导出和验证。

## 功能

- **SGF FF4 格式** - 完整解析和导出标准 SGF 格式棋谱
- **中文编码** - 自动识别 GBK、GB2312、UTF-8 等编码
- **棋谱验证** - 检查着法合法性、劫规则等
- **棋盘** - 支持 9/13/19 路围棋棋盘
- **GUI** - 基于 egui 框架，支持明暗主题
- **编辑** - 落子、删除、评论、游戏信息编辑

## 快速开始

```bash
git clone <your-repo-url>
cd go_game
cargo run
```

## 快捷键

| 快捷键 | 功能 |
|--------|------|
| `←` | 上一步 |
| `→` | 下一步 |
| `Home` | 跳至首步 |
| `End` | 跳至末步 |
| `Ctrl+Z` | 撤销 |
| `Ctrl+Shift+Z` | 重做 |
| `鼠标滚轮` | 沿主线前进/后退 |

## 项目结构

```
src/
├── main.rs          # 程序入口
├── gui.rs           # 图形界面
├── lib.rs           # 库入口
├── record.rs        # 棋谱记录
├── board/           # 棋盘模块
├── model/           # 数据模型
└── sgf/             # SGF 格式处理
```

## 开发

```bash
cargo build
cargo test
```

## 常见问题

- GPU/驱动问题：尝试切换 `eframe` 渲染后端或更新显卡驱动
- 找不到字体：设置 `SYSTEM_FONT_PATH` 环境变量指向字体文件

## 贡献

- 新功能/重大修复请先在 issue 中讨论
- 提交 PR 前确保 `cargo build` 与 `cargo test` 能通过
- 使用 `rustfmt` 格式化代码
- 为新功能补充文档

## License

MIT