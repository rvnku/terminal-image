use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size};
use crossterm::execute;
use std::io::{Error, stdout};

pub fn get_terminal_size() -> (u16, u16) {
    size().unwrap_or((80, 24))
}

pub struct Terminal;

impl Terminal {
    pub fn new() -> Result<Self, Error> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(stdout(), LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}
