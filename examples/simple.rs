use go_game::prelude::*;
use go_game::{export, parse};

fn main() -> Result<(), go_game::GoError> {
    // 简单演示：解析、验证并导出 SGF
    let sgf = "(;FF[4]SZ[19]KM[6.5];B[pd];W[dd])";

    // parse 返回 Result<GameTree, GoError>
    let tree = parse(sgf)?;

    // 可以在这里对 tree 做一些操作，例如通过 GameTree 构造 GoRecord
    let mut record = GoRecord::new(19);
    // 演示添加着法（返回 Result<(), GoError>）
    record.add_move(Move::new(Color::Black, Point::new(16, 3)))?;

    // 导出为字符串（Result<String, GoError>）
    let out = export(&tree)?;
    println!("Exported SGF:\n{}", out);

    Ok(())
}
