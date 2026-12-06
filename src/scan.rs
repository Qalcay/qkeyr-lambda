use ratatui::macros::vertical;

use crate::value::*;
//use crate::value::{MIN_LETTERS_MATCH, MIN_LETTERS_POOL, MAX_PERIOD, KAPPA_SCORE, MAX_PERIOD, SCORE_AFFINITY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evaluation { Sample, Binary, Speech, Rhythmic, Monotone, Stochastic, Mixed }
// sample is small
// binary is morse
// speech is language duh
// rhythmic is periodic
// monotone is flat signal
// stochastic is completely random*
// mixed is just that, mixed

impl Evaluation {
    pub fn short(self) -> &'static str {
        match self {
            Evaluation::Sample      => "signal is too isolated",        // TooShort
            Evaluation::Binary      => "this signal is morse code",     // Repetitive
            Evaluation::Speech      => "this signal is langauge",       // Language
            Evaluation::Rhythmic    => "this signal has periodicity",   // Periodic
            Evaluation::Monotone    => "this signal is indifferent",    // Flat
            Evaluation::Stochastic  => "this signal is complete noise", // Random
            Evaluation::Mixed       => "this signal is heteromorphic",  // Mixed
        }
    }
    pub fn long(self) -> &'static str {
        match self {
            Evaluation::Sample      => "unreliable, use more characters or values",
            Evaluation::Binary      => "repitition, thus indicates a sawtooth pattern",
            Evaluation::Speech      => "structural, there is an auditory carrier",
            Evaluation::Rhythmic    => "polyalphabetic, method has a known weakness",
            Evaluation::Monotone    => "undefined, produced signal acts like static",
            Evaluation::Stochastic  => "unrelatable, there is no identifiable carrier",
            Evaluation::Mixed       => "schizophrenic, signal is both carried and lost",
        }
    }
}

pub struct Feedback {
    pub bars:           Vec<(char, usize)>,
    pub letters:        usize,
    pub raw10:          f64,
    pub normals:        f64,
    pub top_part:       f64,
    pub minus_top_part: f64,
    pub periodicity:    Option<(usize, f64)>,
    pub friedman:       Option<f64>,
    pub verdict:        Evaluation,
    pub nearest:        Option<(&'static str, f64)>,
}

fn ioc_raw(counts: &[usize]) -> f64 {
    let n: usize = counts.iter().sum();
    if n < 2 { return 0.0; }
    let num: usize = counts.iter().map(|&c| c * c.saturating_sub(1)).sum();
    num as f64 / (n as f64 * (n - 1) as f64)
}

pub fn sockpuppet(counts: &[usize]) -> f64 { 10.0 * ioc_raw(counts) }

fn signal_identity(raw10: f64) -> (&'static str, f64) {
    let mut best = SCORE_AFFINITY[0];
    for r in SCORE_AFFINITY {
        if (r.1 - raw10).abs() < (best.1 - raw10).abs() { best = r; }
    }
    (best.0, (best.1 - raw10).abs())
}

fn column_normals(index: &[usize], period: usize, size: usize) -> f64 {
    let mut totals = 0.0;
    let mut cols = 0usize;
    for start in 0..period {
        let mut counts = vec![0usize; size];
        for &i in index.iter().skip(start).step_by(period) { counts[i] += 1; }
        if counts.iter().sum::<usize>() >= 2 {
            totals += ioc_raw(&counts) * size as f64;
            cols += 1;
        }
    }
    if cols == 0 { 0.0 } else { totals / cols as f64 }
}

fn best_period(index: &[usize], size: usize) -> Option<(usize, f64)> {
    let max_p = MAX_PERIOD.min(index.len() / 2);
    if max_p < 2 || size == 0 { return None; }
    let scores :Vec<(usize, f64)> = (2..=max_p).map(|p| (p, column_normals(index, p, size))).collect();
    let top = scores.iter().map(|s| s.1).fold(0.0_f64, f64::max); // what the f is this notation ????
    scores.into_iter().find(|s| s.1 >= 0.9 * top)
}

fn friedman(raw: f64, n: usize, size: usize) -> Option<f64> {
    if n < 2 || size == 0 { return None; }
    let kr = 1.0 / size as f64;
    let nf = n as f64;
    let den = (nf - 1.0) * raw - kr * nf + KAPPA_SCORE; // kappa as english-rounded
    if den <= 0.0 { return None; }
    let l = (KAPPA_SCORE - kr) * nf / den;
    if l.is_finite() && l > 0.0 { Some(l) } else { None }
}

pub fn evaluation_verdict(letters: usize, norm: f64, period: Option<(usize, f64)>) -> Evaluation {
    if letters < MIN_LETTERS_POOL { return Evaluation::Sample; }
    if norm >= 2.4 { return Evaluation::Binary; }
    if period.is_some() { return Evaluation::Rhythmic; }
    if norm < 0.85 { return Evaluation::Monotone; }
    if norm < 1.2 { return Evaluation::Stochastic; }
    Evaluation::Mixed
}

pub fn analyze(atoz: &[char], src: &str) -> Feedback {
    let size = atoz.len();
    let idx: Vec<usize> = src.chars().filter_map(|c| atoz.iter().position(|&x| x == c)).collect();
    let mut tally = vec![0usize; size];
    for &i in &idx { tally[i] += 1; }
    let bars: Vec<(char, usize)> = atoz.iter().copied().zip(tally.iter().copied()).collect();

    let letters = idx.len();
    let raw = ioc_raw(&tally);
    let norm = raw * size as f64;

    let mut ranked: Vec<usize> = tally.iter().copied().filter(|&n| n > 0).collect();
    ranked.sort_unstable_by(|a, b| b.cmp(a));
    let half = (ranked.len() / 2).max(1);
    let just_top = if ranked.is_empty() { 0.0 } else { sockpuppet(&ranked[..half]) };
    let no_top = sockpuppet(&ranked[3.min(ranked.len())..]);
    let period = best_period(&idx, size).filter(|&(_, s)| norm < 1.5 && s >= 1.4 && s - norm >= 0.25);
    let v = evaluation_verdict(letters, norm, period);
    let nearest = if letters >= MIN_LETTERS_MATCH && v == Evaluation::Speech { Some(signal_identity(raw)) } else { None };
    Feedback {
        bars,
        letters,
        raw10: raw * 10.0,
        normals: norm,
        top_part: just_top,
        minus_top_part: no_top,
        periodicity: period,
        friedman: friedman(raw, letters, size),
        verdict: v, nearest,
    }
}

fn sample_grading(letters: usize) -> &'static str {
    if letters < MIN_LETTERS_MATCH { "short" }
    else if letters < 100 { "thin" }
    else if letters < MIN_LETTERS_POOL { "fair" }
    else { "good" }
}

pub fn summarize(rep: &Feedback) -> Vec<String> {
    let period = match rep.periodicity { Some((p, _)) => format!(" key ~{p}"), None => String::new() };
    vec![
        format!("x10 {:.3} normal {:.2} {} letters", rep.raw10, rep.normals, rep.letters),
        format!("{}{}", rep.verdict.short(), period),
    ]
}

pub fn report_lines(rep: &Feedback) -> Vec<String> {
    let mx = rep.bars.iter().map(|b| b.1).max().unwrap_or(0).max(1);
    let mut out: Vec<String> = rep.bars.iter().filter(|b| b.1 > 0).map(|&(c, n)| {
        let bars = ((10.0 * n as f64 / mx as f64).round() as usize).max(1);
        format!(" {} {:<10} {}", c, "#".repeat(bars), n)
    }).collect();
    if out.is_empty() { return vec!["null".into()]; }
    out.push(String::new());
    out.push(format!(" x10 score {:.3}", rep.raw10));
    out.push(format!(" normalized {:.2}x", rep.normals));
    out.push(format!(" letters used {} sample {}", rep.letters, sample_grading(rep.letters)));
    out.push(format!(" top only {:.3} no top {:.3}", rep.top_part, rep.minus_top_part));
    out.push(match rep.friedman {
        Some(l) => format!(" fried ~{l:.1}"),
        None => " fried - none".into(),
    });
    out.push(format!(" appears as {} ", rep.verdict.long()));
    if let Some((lang, d)) = rep.nearest {
        out.push(format!(" near {lang} ({d:.3})"));
    }
    out
}

#[cfg(test)]
mod tets {
    use super::*;
    use crate::core::Zephyr;

    const SAMPLE_TEXT: &str = "O FIRSTE MEVYNG CRUEL FIRMAMENT, WITH THY DIURNAL SWOUGH THAT CROWDEST AY AND HURLEST AL FRO EST TO OCCIDENT THAT NATURALLY WOLD HOLDE ANOTHER WAY"; // Man of Lawe's Tale 4715
    //const SAMPLE_TEXT: &str = "O firste mevyng cruel firmament, with thy diurnal swough that crowdest ay and hurlest al fro est to occident that naturally wold holde another way"; // Man of Lawe's Tale 4715
    //const SAMPLE_TEXT: &str = "THIS IS A DEFAULT MESSAGE MEANT TO CONVEY NO MEANING OTHER THAN ITSELF AS ITS OWN EXAMPLE";

    #[test]
    fn mono_substitution_will_never_change_ioc() {
        let mut c = Zephyr::new();
        c.mono = true;
        let cxt = c.pass(SAMPLE_TEXT, "", true, None);
        let ax = analyze(&c.atoz, SAMPLE_TEXT);
        let bx = analyze(&c.atoz, &cxt);
        assert!((ax.norm - bx.norm).abs() < 1e-12);
    }

    #[test]
    fn periodic_key_length_is_fungible() {
        let c = Zephyr::new();
        let cxt = c.pass(SAMPLE_TEXT, "APPLE", true, None);
        let r = analyze(&c.atoz, &cxt);
        assert_eq!(r.period.map(|p| p.0), Some(5));
        assert_eq!(r.verdict, Evaluation::Rhythmic);
    }
}
