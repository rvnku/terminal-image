use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size};
use crossterm::execute;
use std::io::{Error, stdout};

pub fn get_terminal_size() -> (u16, u16) {
    size().unwrap_or((80, 24))
}

pub struct Terminal {
    alternate_screen: bool,
}

impl Terminal {
    pub fn new(alternate_screen: bool) -> Result<Self, Error> {
        enable_raw_mode()?;
        if alternate_screen {
            execute!(stdout(), EnterAlternateScreen)?;
        };
        Ok(Self {
            alternate_screen
        })
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.alternate_screen {
            let _ = execute!(stdout(), LeaveAlternateScreen);
        };
        let _ = disable_raw_mode();
    }
}
