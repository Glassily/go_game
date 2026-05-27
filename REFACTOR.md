重构与 API 统一指南
=================

目标
---

- 在可接受若干破坏性改动的前提下，统一库的公共 API 风格，简化使用者上手成本，便于后续维护与扩展。

核心原则
---

- 命名一致：保留 Rust 社区惯例，使用 snake_case 函数/方法名、CamelCase 类型名。
- 统一错误：引入 crate 级别错误类型 `GoError`，各模块实现 `From` 转换并返回 `Result<T, GoError>`。
- 分层导出：保留模块边界（`board`/`model`/`record`/`sgf`），增加 `prelude` 便捷导入常用类型。
- 逐步迁移：对破坏性改动提供短期的 `#[deprecated]` 适配层，发布至少一个版本后移除。
- 文档与示例：每次公有 API 变更都伴随 README/示例更新与迁移说明。

具体建议变更清单（可分步实施）
---

1. 添加 `prelude` 模块：导出 `Board, IllegalMoveError, Color, Move, Point, GoRecord, GameInfo, NodeInfo, StoneMark, default_komi`。使用者可 `use go_game::prelude::*;`。
2. 统一错误类型：新增 `src/error.rs` 定义 `pub enum GoError { Io(std::io::Error), Parse(ParseError), IllegalMove(IllegalMoveError), Sgf(TreeError), Other(String) }`，为现有错误提供 `From` 实现。
3. 规范 `GoRecord` 导航 API：将 `go_prev/go_next/go_first/go_last/go_to` 迁移为 `prev()/next()/first()/last()/go_to_index()`，并保留被弃用的旧名做适配。
4. SGF 接口返回值统一：`parse` 返回 `Result<GameTree, GoError>`（当前为 `Result<GameTree, ParseError>`），`export` 改为 `Result<String, GoError>`（如果需要 I/O 时返回 Err）。
5. 添加 `prelude` 到顶级导出（`lib.rs`），并在 README 中示例说明迁移路径。
6. 提供迁移指南：在 `REFACTOR.md` 与 README 中列出 API 映射（旧名 -> 新名）与示例。

迁移对照（常见调用）
---

- `go_prev()` -> `prev()`
- `go_next()` -> `next()`
- `go_first()` -> `first()`
- `go_last()` -> `last()`
- `go_to(index)` -> `go_to_index(index)`

错误类型迁移
---

- 旧：`Result<T, IllegalMoveError>` -> 新：`Result<T, GoError>`（库通过 `From<IllegalMoveError>` 自动转换，可在返回处使用 `?` 或 `Err(...into())`）
- 旧：`Result<T, ParseError>` -> 新：`Result<T, GoError>`（`From<ParseError>` 已实现）

示例（迁移前 -> 迁移后）
---

- 迁移前： `let tree = parse(s).unwrap();`
- 迁移后： `let tree = parse(s)?; // 主函数返回 Result<..., GoError>`

实施优先级建议
---

- 第一批（低风险）：添加 `prelude`、README 示例、并在 `lib.rs` 中重导出。
- 第二批（中风险）：添加 `error.rs` 并把模块逐步迁移到 `GoError`，为每处改动添加 `From`/适配实现。
- 第三批（高风险）：重命名广泛方法（如 `go_prev` -> `prev`），同时提供 `#[deprecated]` 过渡实现。

发布与兼容策略
---

- 在完成第二批后发布 `0.x` 的兼容性较低版本，清晰标注破坏性变更。
- 保持至少一个小版本内带上兼容适配层，之后移除被弃 API。

下一步
---

- 我将先实现第一批变更（添加 `prelude`、更新 `lib.rs` 并在 README 中添加使用示例），随后运行测试并收集编译错误以计划第二批改动。

如无异议，我现在开始实现第一批（添加 `prelude` 并修改 `lib.rs`）。
