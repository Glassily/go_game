# Go Game - 围棋 SGF 编辑器

一个使用 Rust 编写的围棋棋谱编辑器，支持 SGF 格式的解析、导出和验证。

## 功能特性

### 核心功能

- **SGF FF4 格式支持** - 完整解析和导出标准 SGF 格式棋谱
- **中文编码自动检测** - 自动识别 GBK、GB2312、UTF-8 等编码
- **棋谱验证** - 检查着法合法性、劫规则等，支持严格/宽松两种验证模式
- **让子棋支持** - 支持 2-5 子让子，自动放置星位棋子

### 棋盘功能

- **标准棋盘** - 支持 9/13/19 路围棋棋盘显示
- **落子合法性检查** - 严格的围棋规则验证（禁着点、劫规则、自杀着法）
- **提子计算** - 自动统计双方被提子数

### 图形界面

- **现代化 UI** - 基于 egui 框架，支持明暗主题切换
- **棋盘交互** - 鼠标点击落子、右键菜单操作
- **棋谱导航** - 前进、后退、首步、末步快捷导航
- **鼠标滚轮** - 在棋盘区域使用滚轮沿主线前进/后退
- **游戏树面板** - 可视化显示分支变着，支持节点增删
- **右键菜单** - 支持落子、删除着法、查看着法信息

### 编辑功能

- **编辑模式** - 自由落子、删除着法
- **评论编辑** - 每一步可添加和编辑文字评论
- **游戏信息编辑** - 黑方，白方、日期、贴目、结果等元数据

### 文件操作

- **新建/打开/保存** - 完整的 SGF 文件操作
- **另存为** - 支持保存副本

## 项目结构

``` text
src/
├── main.rs          # 程序入口
├── gui.rs           # 图形界面（egui）
├── lib.rs           # 库入口与公共 API
├── record.rs        # 棋谱记录管理（核心数据结构）
├── board/           # 棋盘模块
│   ├── board.rs     # 棋盘逻辑与合法性检查
│   └── mod.rs
├── model/           # 数据模型
│   ├── color.rs     # 棋子颜色（黑/白）
│   ├── move.rs      # 落着（包含打吃方向）
│   ├── point.rs     # 点位坐标（SGF 格式转换）
│   └── mod.rs
└── sgf/             # SGF 格式处理
    ├── parser.rs    # SGF 解析器
    ├── exporter.rs  # SGF 导出器
    ├── validator.rs # 棋谱验证器
    ├── property.rs  # SGF 属性定义与转换
    ├── tree.rs      # 游戏树结构（GameTree、Node）
    └── mod.rs
```

## 依赖

| 依赖 | 版本 | 用途 |
|------|------|------|

| `egui` / `eframe` | 0.34.2 | 图形界面框架 |
| `chardetng` | 1.0.0 | 字符编码检测 |
| `encoding_rs` | 0.8.35 | 字符编码转换 |
| `rfd` | 0.17.2 | 原生文件对话框 |

## 快速开始

### 运行 GUI 编辑器

```bash
cargo run
```

### 作为库使用

```rust
// 使用 prelude 导入常用类型与函数
use go_game::prelude::*;
use go_game::{parse, export, validate};

fn main() -> Result<(), go_game::GoError> {
    // 解析 SGF（返回 Result<GameTree, GoError>）
    let sgf = "(;FF[4]SZ[19]KM[6.5];B[pd];W[dd])";
    let tree = parse(sgf)?;

    // 导出 SGF（返回 Result<String, GoError>）
    let exported = export(&tree)?;
    println!("exported sgf:\n{}", exported);

    // 验证棋谱（宽松模式）
    let result = validate(&tree);
    assert!(result.is_valid());

    // 操作棋盘
    let mut board = Board::new(19);
    board.set(Point::new(3, 3), Color::Black);

    // 创建对局记录并添加着法（返回 Result<(), GoError>）
    let mut record = GoRecord::new(19);
    record.add_move(Move::new(Color::Black, Point::new(3, 3)))?;

    // 正常退出
    Ok(())
}
```

### 公共 API

```rust
// 推荐通过 prelude 导入常用类型
use go_game::prelude::*;

// 或者按需导入模块
use go_game::sgf::{GameTree, Node, Property};
use go_game::{parse, export, validate};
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
| `鼠标滚轮` | 在棋盘区域沿主线前进/后退 |

## 验证功能

`SgfValidator` 检查以下规则：

- **着法合法性** - 落子位置有效性、棋盘边界
- **落子顺序** - 必须黑白交替
- **劫规则** - 防止即时劫重复
- **自杀着法** - 不允许无气的着法
- **让子棋规则** - 让子棋第一步必须为白棋
- **连续 Pass** - 连续两个 Pass 但没有对局结果
- **编码规范** - 严格模式下检查未知属性名

## License

MIT

## 更多文档

- 使用说明: [USAGE.md](USAGE.md)
- 贡献指南: [CONTRIBUTING.md](CONTRIBUTING.md)
