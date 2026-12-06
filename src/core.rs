use crate::value::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modus { Vmode, Bmode, Imode } // (V)igenere, (B)eaufort, (I)nverse

impl Modus {
    pub fn tak(self) -> &'static str {
        match self { Modus::Vmode => "", Modus::Bmode => "", Modus::Imode => "" }
    }
    pub fn nomena(self) -> &'static str {
        match self { Modus::Vmode => "VIGENERE", Modus::Bmode => "BEAUFORT", Modus::Imode => "INVERTED" }
    }
    pub fn change(self) -> Modus {
        match self { Modus::Vmode => Modus::Bmode, Modus::Bmode => Modus::Imode, Modus::Imode => Modus::Vmode }
    }
    pub fn swap_vmode_bmode(&mut self) {
        *self = match *self { Modus::Vmode => Modus::Bmode, _ => Modus::Vmode };
    }
    pub fn swap_bmode_imode(&mut self) {
        *self = match *self { Modus::Bmode => Modus::Imode, _ => Modus::Bmode };
    }
}

pub struct Zephyr {
    pub atoz: Vec<char>,
    pub mode: Modus,
    pub auto: bool,
    pub mono: bool,
    pub mono_seed: String,
    //pub : ,
}

impl Zephyr {
    pub fn new() -> Self {
        Self {
            atoz: ATOZ_STRING.chars().collect(),
            mode: Modus::Vmode,
            auto: false,
            mono: false,
            mono_seed: DEFAULT_MONO_STRING.into(),
        }
    }

    pub fn atoz_str(&self) -> String { self.atoz.iter().collect() }
    fn index(&self, c: char) -> Option<usize> {
        self.atoz.iter().position(|&x| x == c)
    }
    pub fn letters_used(&self, s: &str) -> String {
        s.chars().filter(|c| self.atoz.contains(c)).collect()
    }
    pub fn weave_into_place(&self, stitch: &str, sym: &str) -> String {
        let mut it = sym.chars();
        let mut out = String::with_capacity(stitch.len());
       for c in stitch.chars() {
           if self.atoz.contains(&c) {
               match it.next() { Some(n) => out.push(n), None => break }
           } else {
               out.push(c);
           }
       }
       out
    }

    pub fn mono_row(&self) -> Vec<char> {
        let mut seen = HashSet::new();
        let mut out = Vec::with_capacity(self.atoz.len());
        for c in self.mono_seed.chars().chain(self.atoz.iter().copied()) {
            if self.atoz.contains(&c) && seen.insert(c) { out.push(c); }
        }
        out
    }

    pub fn pass(&self, source: &str, key: &str, enc: bool, stream: Option<&str>) -> String {
        if self.mono { self.pass_mono(source, enc) }
        else { self.pass_poly(source, key, enc, stream) }
    }

    pub fn pass_mono(&self, source: &str, enc: bool) -> String {
        let row = self.mono_row();
        source.chars().map(|c| {
            if enc {
                match self.index(c) { Some(i) => row[i], None => c }
            } else {
                match row.iter().position(|&x| x == c) { Some(i) => self.atoz[i], None => c }
            }
        }).collect()
    }

    pub fn pass_poly(&self, source: &str, key: &str, enc: bool, stream: Option<&str>) -> String {
        let n = self.atoz.len();
        let k: Vec<usize> = key.chars().filter_map(|c| self.index(c)).collect();
        if k.is_empty() { return String::new(); }
        let pinned: Option<Vec<usize>> = stream.map(|s| s.chars().filter_map(|c| self.index(c)).collect());
        let mut out = String::with_capacity(source.len());
        let mut plain: Vec<usize> = Vec::new();
        let mut done: Vec<usize> = Vec::new();
        let mut comp = 0usize;

        for c in source.chars() {
            let Some(p) = self.index(c) else { out.push(c); continue };
            plain.push(p);
            let k_i = if self.auto && comp >= k.len() {
                match &pinned {
                    Some(pn) => *pn.get(comp - k.len()).unwrap_or(&0),
                    None => if enc { plain[comp - k.len()] } else { done[comp - k.len()] },
                }
            } else {
                k[comp % k.len()]
            };
            let factor = match (self.mode, enc) {
                (Modus::Vmode, true)    => (p + k_i) % n,
                (Modus::Vmode, false)   => (p + n - k_i) % n,
                (Modus::Bmode, _)       => (k_i + n - p) % n,
                (Modus::Imode, true)    => (p + n - k_i) % n,  // this really can be the Vmode just swapped, claude
                (Modus::Imode, false)   => (p + k_i) % n
            };
            done.push(factor);
            out.push(self.atoz[factor]);
            comp += 1;
        }
        out
    }

    pub fn caesar_salad(&self, serve: &str) -> Vec<String> {
        let n = self.atoz.len();
        (0..n).map(|s| {
            let dish: String = serve.chars().map(|c| match self.index(c) {
                Some(i) => self.atoz[(i + s) % n],
                None => c,
            }).collect();
            format!("<__{s:02} % {dish}>")
        }).collect()
    }

    pub fn atbash(&self, s: &str) -> String {
        let n = self.atoz.len();
        s.chars().map(|c| match self.index(c) {
            Some(i) => self.atoz[n - 1 - i],
            None => c,
        }).collect()
    }

    pub fn arith(&self, xa: &str, xb: &str, plus: bool) -> String {
        let n = self.atoz.len();
        let x: Vec<usize> = xa.chars().filter_map(|c| self.index(c)).collect();
        let y: Vec<usize> = xb.chars().filter_map(|c| self.index(c)).collect();
        if xa.is_empty() || y.is_empty() { return String::new(); }
        let letters: String = (0..xa.len()).map(|i| {
            let k = y[i % y.len()];
            self.atoz[if plus { (x[i] + k) % n } else { (x[i] + n - k) % n }]
        }).collect();
        self.weave_into_place(xa, &letters)
    }

    pub fn tableau(&self) -> Vec<String> {
        let d = self.atoz.len();
        (0..d).map(|shift| {
            (0..d).map(|i| self.atoz[(i + shift) % d].to_string()).collect::<Vec<_>>().join(" ")
        }).collect()
    }

    pub fn drag_cribs(&self, text: &str, crib: &str, limit: Option<usize>, pad: &str) -> Vec<String> {
        let xn = self.atoz.len();
        let xt: Vec<usize> = text.chars().filter_map(|xc| self.index(xc)).collect();
        let xc: Vec<usize> = crib.chars().filter_map(|ch| self.index(ch)).collect();
        if xc.is_empty() || xt.len() < xc.len() { return Vec::new(); }
        let pad: Vec<char> = if pad.is_empty() { vec!['-'] } else { pad.chars().collect() };
        let stops = (xt.len() - xc.len() + 1).min(limit.unwrap_or(MAX_STEP)).min(MAX_STEP);
        (0..stops).map(|off| {
            let row: String = (0..xt.len()).map(|i| {
                if i >= off && i < off + xc.len() {
                    let xp = xc[i - off];
                    self.atoz[match self.mode {
                        Modus::Vmode => (xt[i] + xn - xp) % xn,
                        Modus::Bmode => (xt[i] + xp) % xn,
                        Modus::Imode => (xp + xn - xt[i]) % xn,
                    }]
                } else {
                    pad[i % pad.len()]
                }
            }).collect();
            format!("<{:04}> * {}", off + 1, self.weave_into_place(text, &row))
        }).collect()
    }

    pub fn rotates(s: &str, xk: usize) -> String {
        let vector: Vec<char> = s.chars().collect();
        if vector.is_empty() { return String::new(); }
        let xk = xk % vector.len();
        vector[xk..].iter().chain(vector[..xk].iter()).collect()
    }

    pub fn line_rotation(&self,
        src: &str,
        key: &str,
        text: &str,
        left: bool,
        rotate_key: bool,
        lead: bool) -> Vec<String> {
        let letters = self.letters_used(src);
        let n = letters.chars().count();
        if n == 0 { return Vec::new(); }
        let arrow = if left { '<' } else { '>' };
        let pin = if self.auto && !lead { Some(self.letters_used(text)) } else { None };
        (0..n.min(MAX_STEP)).map(|j| {
            let xk = if left { j } else { (n - j) % n };
            let rl = Self::rotates(&letters, xk);
            let shown = self.weave_into_place(src, &rl);
            let line = if rotate_key {
                self.pass(text, &rl, true, None)
            } else {
                self.pass(&shown, key, true, pin.as_deref())
            };
            format!("<{:04}> {} {} # {}", j + 1, arrow, shown, line)
        }).collect()
    }
}

pub fn reverse(s: &str) -> String { s.chars().rev().collect() }

pub fn keyed_alphabet(seed: &str) -> Vec<char> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for c in seed.to_uppercase().chars().filter(|c| c.is_ascii_alphabetic()) {
        if seen.insert(c) { out.push(c); }
    }
    for c in ATOZ_STRING.chars() {
        if seen.insert(c) { out.push(c); }
    }
    out
}

pub fn clean(s: &str) -> String {
    s.to_uppercase().chars().filter(|c| c.is_ascii_alphabetic()).collect()
}

pub fn clean_text(s: &str) -> String { s.to_uppercase() }

#[cfg(test)]
mod tests {
    use super::*;
    fn cipher(mode: Modus, auto: bool) -> Zephyr {
        let mut c = Zephyr::new();
        c.mode = mode;
        c.auto = auto;
        c
    }

    #[test]
    fn vig_for_known_vectors() {
        assert_eq!(Zephyr::new().pass("THISISADEFAULTMESSAGE", "DEFAULT", true, None), "WLNSCDTGIKAOWMPIXSURX");
    }

    #[test]
    fn does_not_run_key_on_spaces() {
        assert_eq!(Zephyr::new().pass("THIS IS A DEFAULT MESSAGE", "DEFAULT", true, None), "WLNS CD T GIKAOWM PIXSURX");
    }

    #[test]
    fn every_mode_round_trips_with_and_without_autokey() {
        for auto in [false, true] {
            for mode in [Modus::Vmode, Modus::Bmode, Modus::Imode] {
                let c = cipher(mode, auto);
                let cxt = c.pass("THIS IS, A DEFAULT MESSAGE!", "KEY", true, None);
                assert_eq!(c.pass(&cxt, "KEY", false, None), "THIS IS, A DEFAULT MESSAGE!", "{mode:?} auto={auto}");
            }
        }
    }

    #[test]
    fn mono_round_trip_with_punctuation() {
        let mut c = Zephyr::new();
        c.mono = true;
        let cxt = c.pass("HELLO, WORLD", "IGNORED", true, None);
        assert_eq!(cxt, "ITSSG, VGKSR");
        assert_eq!(c.pass(&cxt, "IGNORED", false, None), "HELLO, WORLD");
    }

    #[test]
    fn mono_row_will_always_be_a_permutation() {
        let mut c = Zephyr::new();
        c.atoz = keyed_alphabet("ZEBRA");
        for seed in ["QWERTY", "ZZ!!ZEBRA", "", "notletters123"] {
            c.mono_seed = seed.into();
            let mut row = c.mono_row();
            let mut az = c.atoz.clone();
            row.sort();
            az.sort();
            assert_eq!(row, az, "seed {seed:?}");
        }
    }

    #[test]
    fn crib_dragging_will_stop_at_key_length() {
        let c = Zephyr::new();
        let rows = c.drag_cribs("LXFOPV EF RNHR", "ATTACK", Some(5), "X");
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0], "<0001> * LEMONL XX XXXX");
    }

    #[test] // (k)ey.... (k), where 'ey' are cutoff, but (k) will still run at final letter of cipher/drag
    fn crib_dragging_will_run_through_the_full_text() {
        let c = Zephyr::new();
        assert_eq!(c.drag_cribs("LXFOPVEFRNHR", "ATTACK", None, "X").len(), 7);
    }

    #[test]
    fn goodbye_is_on_25th_row() {
        assert!(Zephyr::new().caesar_salad(crate::value::QUITING_MESSAGE)[25].contains("SEE YOU LATER!"));
    }
}
