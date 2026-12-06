use crate::scan;
use crate::app::Core;
use crate::value::{MAX_BAR, UI_LEFT_PERCENT};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

const TEXT:     Color = Color::Rgb(222, 222, 222);
const DIM:      Color = Color::Rgb(111, 111, 111);
const BOLD:     Color = Color::Rgb(198, 198, 198);
const ERROR:    Color = Color::Rgb(233, 117, 117);
const WARNING:  Color = Color::Rgb(202, 166, 99);
const CHECK:    Color = Color::Rgb(144, 198, 144);
const DRAW:     Color = Color::Rgb(90, 90, 90);

pub fn draw(f: &mut Frame, app: &Core, input: &str, scroll: usize) {
    let [left_panel, right_panel] = Layout::horizontal([
        Constraint::Percentage(UI_LEFT_PERCENT),
        Constraint::Min(24),
    ]).areas(f.area());
    let [fields, status, log, prompt] = Layout::vertical([
        Constraint::Length(7),
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(3),
    ]).areas(left_panel);
    let [ioc, ioc_score, caeser] = Layout::vertical([
        Constraint::Percentage(55),
        Constraint::Length(4),
        Constraint::Min(4),
    ]).areas(right_panel);

    draw_fields(f, app, fields);
    draw_status(f, app, status);
    draw_log(f, app, log, scroll);
    draw_prompt(f, input, prompt);

        let report = scan::analyze(&app.zif.atoz, &app.cash);
    let inner = inner_size(ioc);
    let bars = bar_lines(&report.bars, inner.0, inner.1);
    f.render_widget(panel(bars, " IoC [$] "), ioc);
    f.render_widget(panel(scan::summarize(&report), " IoC -> "), ioc_score);

    let (w, h) = inner_size(caeser);
    let rows: Vec<String> = app.zif.caesar_salad(&app.caeser_dressing())
        .iter()
        .take(h)
        .map(|l| elide(l, w))
        .collect();
    let title = format!(" caeser of {} ", app.caeser_set);
    f.render_widget(panel(rows, &title), caeser);
}

pub fn draw_fields(f: &mut Frame, app: &Core, area: Rect) {
    let (w, _) = inner_size(area);
    let score_w = w.saturating_sub(2);
    let rows = [
        ('&', app.text.clone()),
        ('!', app.word.clone()),
        ('@', app.zif.atoz_str()),
        ('#', app.hash.clone()),
        ('$', app.cash.clone()),
        //('%', app.()),
    ];
    let lines: Vec<Line> = rows.iter().map(|(sym, v)| Line::from(vec![
        Span::styled(format!("{sym} "), Style::new().fg(DIM)),
        Span::styled(elide(v, score_w), Style::new().fg(TEXT)),
    ])).collect();
    f.render_widget(Paragraph::new(lines).block(block("fields")), area);
}

pub fn draw_status(f: &mut Frame, app: &Core, area: Rect) {
    let on = |b: bool| if b { "on" } else { "off" };
    let s = format!(
        "mode: {} {} | autokey: {} | mono: {} | lead: {} | pad: {}",
        app.zif.mode.name(),
        app.zif.mode.pen(),
        on(app.zif.auto),
        on(app.zif.mono),
        on(app.lead),
        app.pad,
    );
    let (w, _) = inner_size(area);
    f.render_widget(panel(vec![elide(&s, w)], "status"), area);
}

fn draw_log(f: &mut Frame, app: &Core, area: Rect, scroll: usize) {
    let (_, h) = inner_size(area);
    let length = app.log.len();
    let end = length - scroll.min(length);
    let start = end.saturating_sub(h);
    let lines: Vec<Line> = app.log[start..end].iter()
        .map(|l| Line::from(Span::styled(l.clone(), Style::new().fg(tone(l)))))
        .collect();
    let title = if scroll > 0 { format!("log (scrolled {scroll}, pagedown to return)") } else { "log".into() };
    f.render_widget(Paragraph::new(lines).block(block(&title)), area);
}

fn draw_prompt(f: &mut Frame, input: &str, area: Rect) {
    let (w, _) = inner_size(area);
    let shown_prompt: String = {
        let n = input.chars().count();
        let room = w.saturating_sub(3);
        input.chars().skip(n.saturating_sub(room)).collect()
    };
    f.render_widget(panel(vec![format!("> {shown_prompt}")], "console"), area);
    let x = area.x + 1 + 2 + shown_prompt.chars().count() as u16;
    f.set_cursor_position((x.min(area.x + area.width.saturating_sub(2)), area.y + 1));
}

fn tone(line: &str) -> Color {
    if line.starts_with(">>") { DIM }
    else if line.contains("<eror>") { ERROR }
    else if line.contains("<void>") { WARNING }
    else if line.contains("<save>") || line.contains("<load>") { CHECK }
    else { TEXT }
}

fn block(title: &str) -> Block<'static> {
    Block::bordered()
        .title(format!(" {title}"))
        .border_style(Style::new().fg(DRAW))
}

fn panel(lines: Vec<String>, title: &str) -> Paragraph<'static> {
    let lines: Vec<Line> = lines.into_iter()
        .map(|l| Line::from(Span::styled(l, Style::new().fg(TEXT)))).collect();
    Paragraph::new(lines).block(block(title))
}

fn inner_size(r: Rect) -> (usize, usize) {
    (r.width.saturating_sub(2) as usize, r.height.saturating_sub(2) as usize)
}

pub fn elide(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width { return s.to_string(); }
    if width <= 2 { return s.chars().take(width).collect(); }
    let keep = width - 2;
    let tail = keep / 3;
    let head = keep - tail;
    let h: String = s.chars().take(head).collect();
    let t: String = s.chars().skip(n - tail).collect();
    format!("{h}..{t}")
}

pub fn bar_lines(bars: &[(char, usize)], width: usize, height: usize) -> Vec<String> {
    if bars.is_empty() || width == 0 || height == 0 { return Vec::new(); }
    let b_cols = bars.len().div_ceil(height);
    let b_rows = bars.len().div_ceil(b_cols);
    let col_w = width / b_cols;
    let mx = bars.iter().map(|b| b.1).max().unwrap_or(0).max(1);
    let count_w = mx.to_string().len();
    let bar_w = col_w.saturating_sub(2 + 1 + count_w + 1).min(MAX_BAR);

    let mut out = vec![String::new(); b_rows];
    for (i, &(ch, n)) in bars.iter().enumerate() {
        let length = if n == 0 { 0 } else {
            ((bar_w as f64 * n as f64 / mx as f64).round() as usize).max(1).min(bar_w.max(1))
        };
        let cell = format!("{} {:<bw$} {:>cw$}", ch, "#".repeat(length), n, bw = bar_w, cw = count_w);
        out[i % b_rows].push_str(&format!("{:<w$}", cell, w = col_w));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elide_constrained_to_width() {
        let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(2);
        for w in [60, 24, 10, 3, 2, 0] {
            assert!(elide(&s, w).chars().count() <= w, "width {w}");
        }
        assert_eq!(elide(&s, 24), "ABCDEFGHIJKLMNO...TUVWXYZ");
    }
    #[test]
    fn bars_fold_to_fit() {
        let bars: Vec<(char, usize)> = ('A'..='Z').zip(0..).collect();
        let lines = bar_lines(&bars, 36, 13);
        assert_eq!(lines.len(), 13);
        assert!(lines.iter().all(|l| l.chars().count() <= 36));
    }
}
