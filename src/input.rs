use std::time::{Duration, Instant};
use crossterm::event::{poll, read, Event, KeyCode, KeyEvent, KeyModifiers};
use anyhow::Result;

pub fn is_exit_key(key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Enter | KeyCode::Char('\r') => true,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => true,
        _ => false,
    }
}

pub fn is_pause_key(key: KeyEvent) -> bool {
    key.code == KeyCode::Char(' ')
}

pub fn get_key_nonblock(timeout_ms: u64) -> Option<KeyEvent> {
    if poll(Duration::from_millis(timeout_ms)).ok()? {
        if let Event::Key(key) = read().ok()? {
            return Some(key);
        }
    }
    None
}

pub fn wait_for_exit() -> Result<()> {
    loop {
        if let Some(key) = get_key_nonblock(50) {
            if is_exit_key(key) {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn handle_animation_input(
    paused: &mut bool,
    next_time: &mut Instant,
    pause_start: &mut Instant,
) -> bool {
    if let Some(key) = get_key_nonblock(1) {
        if is_exit_key(key) {
            return true;
        }
        if is_pause_key(key) {
            if *paused {
                let pause_duration = Instant::now() - *pause_start;
                *next_time += pause_duration;
            } else {
                *pause_start = Instant::now();
            }
            *paused = !*paused;
        }
    }
    false
}
