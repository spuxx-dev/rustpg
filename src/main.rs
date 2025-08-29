pub mod interface;
pub mod player;

use interface::Output;
use player::creation::create_player;

fn main() {
    Output::new(&[
        "╭──────────── ⋆⋅☆⋅⋆ ─────────────╮",
        "│      WELCOME, SPACEFARER!      │",
        "╰──────────── ⋆⋅☆⋅⋆ ─────────────╯",
    ])
    .with_leading_newline()
    .with_trailing_newline()
    .build();

    create_player();
}
