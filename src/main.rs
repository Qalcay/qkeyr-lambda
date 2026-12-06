mod scan;       // analysis.rs
mod app;        // app.rs
mod core;       // engine.rs
mod store;      // preset.rs
mod value;      // knobs.rs + values.rs
mod view;       // ui.rs

// proj
use app::Core;
use value::*;

// std
use std::io;
use std::time::Duration;

// deps
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;

#[derive(Default)]
struct Query {
    com_use:        String,         // input
    com_log:        Vec<String>,    // history
    com_pos:        Option<usize>,  // up down in list of past used commands
    com_scroll:     usize,
}

impl Query {
    fn recall(&mut self, line: &str) {
        if self.com_log.last().map(|l| l.as_str()) != Some(line) {
            self.com_log.push(line.to_string());
            if self.com_log.len() > MAX_LOG { self.com_log.remove(0); }
        }
        self.com_pos = None;
    }
    fn back(&mut self) {
        if self.com_log.is_empty() { return; }
        let tap = match self.com_pos { Some(i) => i.saturating_sub(1), None => self.com_log.len() - 1 };
        self.com_pos = Some(tap);
        self.com_use = self.com_log[tap].clone();
    }
    fn forward(&mut self) {
        match self.com_pos {
            Some(tap) if tap + 1 < self.com_log.len() => {
                self.com_pos = Some(tap + 1);
                self.com_use = self.com_log[tap + 1].clone();
            }
            _ => { self.com_pos = None; self.com_use.clear(); }
        }
    }
}

fn main() -> io::Result<()> {
    let mut proc = Core::new(store::Store::default_file_path(), Some(store::working_dir()));
    //proc.start(); // not needed migration and post of version, just leave untouched for now

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut proc);
    ratatui::restore();
    if proc.quit && COPY_FILE_ON_EXIT {
        let _ = proc.store.copy_to(&store::exe_dir());
    }
    result
}

fn run(terminal: &mut DefaultTerminal, proc: &mut Core) -> io::Result<()> {
    let mut p = Query::default();
    loop {
        terminal.draw(|f| view::draw(f, proc, &p.com_use, p.com_scroll))?;
        if proc.quit {
            std::thread::sleep(Duration::from_millis(PAUSE_COUNTER_SHORT));
            return Ok(());
        }
        let Event::Key(key) = event::read()? else { continue };
        if key.kind != KeyEventKind::Press { continue };
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {}
            KeyCode::Char(ch) => p.com_use.push(ch),
            KeyCode::Backspace => { p.com_use.pop(); }
            KeyCode::Esc => p.com_use.clear(),
            KeyCode::Up => p.forward(),
            KeyCode::Down => p.back(),
            /*KeyCode::Char("NumPad+") // no easy pageup on compact kb
                => p.com_scroll = p.com_scroll.saturating_add(UI_SCROLL_STEP),
            KeyCode::Char("NumPad-") // '' ''
                => p.com_scroll = p.com_scroll.saturating_sub(UI_SCROLL_STEP),*/
            KeyCode::Enter => {
                let line = std::mem::take(&mut p.com_use);
                if !line.trim().is_empty() { p.recall(&line); }
                proc.handle(&line);
                p.com_scroll = 0;
            }
            _ => {}
        }
    }
}
