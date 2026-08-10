pub fn rgb2ansi(r: u8, g: u8, b: u8, fg: bool) -> String {
    let prefix = if fg { "38" } else { "48" };
    format!("\x1b[{};2;{};{};{}m", prefix, r, g, b)
}

pub fn color4semiblock(fg: (u8, u8, u8), bg: (u8, u8, u8), cell: char) -> String {
    format!("{}{}{}", rgb2ansi(fg.0, fg.1, fg.2, true), rgb2ansi(bg.0, bg.1, bg.2, false), cell)
}

pub fn color4block(color: (u8, u8, u8), cell: char, fg: bool) -> String {
    format!("{}{}", rgb2ansi(color.0, color.1, color.2, fg), cell)
}
