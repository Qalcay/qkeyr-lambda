use crate::scan;
use crate::core::*;
use crate::value::*;
use crate::store::*;
use crate::view::*;
use std::collections::HashSet;
use std::path::PathBuf;

pub struct Core {
    pub zif: Zephyr,
    pub word: String,
    pub text: String,
    pub hash: String,
    pub cash: String,
    pub pad: String,
    pub lead: bool,
    pub caeser_set: char,
    pub log: Vec<String>,
    pub store: Store,
    pub spare_dir: Option<PathBuf>,
    pub quit: bool,
}

impl Core {
    pub fn new(store: Store, spare_dir: Option<PathBuf>) -> Self {
        let mut core = Self {
            zif: Zephyr::new(),
            word: "DEFAULT".into(),
            text: "THIS IS A DEFAULT MESSAGE".into(),
            hash: String::new(),
            cash: String::new(),
            pad: "-".into(),
            lead: true,
            caeser_set: '$',
            log: Vec::new(),
            store,
            spare_dir,
            quit: false,
        };
        core.both();
        core
    }

    /*pub fn start(&mut self) {
        match self.store.migrate_legacy() {
            Ok(0) => {}
            Ok(n) => self.say(format!("<load> - migrate {n} presets from {} .jsonl", )),
        }
    }*/

    pub fn say(&mut self, line: impl Into<String>) {
        self.log.push(line.into().replace('\t', " "));
        if self.log.len() > MAX_LOG {
            let extra = self.log.len() - MAX_LOG;
            self.log.drain(..extra);
        }
    }

    pub fn say_to_all(&mut self, lines: Vec<String>) {
        for l in lines { self.say(l); }
    }

    pub fn both(&mut self) {
        self.hash = self.zif.pass(&self.text, &self.word, true, None);
        self.cash = self.zif.pass(&self.text, &self.word, false, None);
    }

    pub fn caeser_dressing(&self) -> String {
        self.field_attache(self.caeser_set).unwrap_or_default()
    }

    pub fn field_attache(&self, sym: char) -> Option<String> {
        match sym {
            '&' => Some(self.text.clone()),
            '!' => Some(self.word.clone()),
            '@' => Some(self.zif.atoz_str()),
            '#' => Some(self.hash.clone()),
            '$' => Some(self.cash.clone()),
            '%' => Some(self.zif.mono_row().iter().collect()), // a LAMBDA ??
            //'^' => Some(()),
            //'~' => Some(()),
           _ => None,
        }
    }

    pub fn field_attachement(&mut self, sym: char, tmp: &str) -> bool {
        match sym {
            '&' => { self.text = clean_text(tmp); true } // allows spaces
            '!' => { self.word = clean(tmp); true }
            '@' => {
                let mut stage = HashSet::new();
                let a_z: Vec<char> = clean(tmp).chars().filter(|&zif| stage.insert(zif)).collect();
                if a_z.is_empty() { return false; }
                self.zif.atoz = a_z;
                true
            }
            '%' => { self.zif.mono_seed = clean(tmp); true } // Lambda ?
            _ => false,
        }
    }

    pub fn handle(&mut self, raw: &str) {
        let read = raw.trim();
        if read.is_empty() { return; }
        self.say(format!(" >> {read}"));

        match read {
            "/q!" | "/Q!" => {
                let bye = Zephyr::new().caesar_salad(QUITING_MESSAGE);
                self.say_to_all(bye);
                self.quit = true;
                return;
            }
            "/h" | "/H" => { self.say_to_all(MANPAGE.lines().map(String::from).collect()); return; }
            "/v" | "/V" => { self.say(VERSION_NAME); return; }
            "/:" | "/;" => {
                let ps = self.store.load();
                self.say(format!("<file> {}" self.store.file().display()));
                if ps.is_empty() { self.say("<void> ? 'absent' "); }
                let lines: Vec<String> = ps.iter().map(|p|
                    format!("{:<12} {} {}", p.name, p.case, elide(&p.spec, UI_LIST_WIDTH))).collect();
                self.say_to_all(lines);
                return;
            }
            "/f" | "/F" => {
                self.lead = !self.lead;
                self.say(format!("<lead> ~ {}", self.lead));
                return;
            }
            _ => {}
        }

        if let Some(p) = read.strip_prefix("~*") {
            let p = clean(p.trim());
            if !p.is_empty() { self.pad = p; }
            self.say(format!("<pad.> ~ {}", self.pad));
            return;
        }

        if let Some(rest) = read.strip_prefix(",,") {
            let src = match rest.trim() {
                "" => self.cash.clone(),
                sym if sym.chars().count() == 1 => self
                    .field_attache(sym.chars().next().unwrap_or(' '))
                        .unwrap_or_else(|| clean_text(sym)),
                lit => clean_text(lit),
            };
            let report = scan::analyze(&self.zif.atoz, &src);
            self.say_to_all(scan::report_lines(&report));
            return;
        }

        let mut chars = read.chars();
        let sig = chars.next().unwrap_or(' ');
        let arg = chars.as_str().trim();
        let mut called = true;
        let mut served = true;

        match sig {
            '&' => self.text = clean_text(arg),
            '!' => self.word = clean(arg),
            '@' => {
                if !self.field_attachement('@', arg) { self.say("<null> 0 "); served = false; }
            }
            '.' => self.zif.atoz = keyed_alphabet(arg),
            '%' => {
                self.zif.mono_seed = clean(arg);
                let get_row: String = self.zif.mono_row().iter().collect();
                self.say(format!("<mono> % {get_row}"));
            }
            '^' => match arg {
                "&" => self.word = reverse(&self.word),
                "!" => self.zif.atoz.reverse(),
                "@" => self.text = reverse(&self.text),
                rs => { self.say(format!("<swap> ^ {}", reverse(rs))); served = false; }
            },
            '`' => match arg {
                "&" => self.text = self.zif.atbash(&self.text),
                "!" => self.word = self.zif.atbash(&self.word),
                "@" => self.zif.atoz.reverse(),
                rs => {
                    let rt = self.zif.atbash(&clean_text(rs));
                    self.say(format!("<swap ` {rt}>"));
                    served = false;
                }
            },
            '=' => { self.com_arithmetic(arg); served = false; }
            '*' => { self.com_crib(arg); served = false; }
            '<' | '>' => { self.com_rot(arg, sig == '<'); served = false; }
            ':' => { served = self.com_load(arg); }
            ';' => { served = self.com_save(arg); served = false; }
            _ => { called = false; served = false; }
        }

        if called {
            if served { self.both(); }
            return;
        }

        if read.chars().count() != 1 { self.say("<void> ~ ?"); return; }
        match read {
            "q" | "Q" => {
                let lineouts = vec![
                    format!("<a..z> @ {}", self.zif.atoz_str()),
                    //format!("<mono> {}", self.),
                    format!("<word> ! {}", self.word),
                    format!("<text> & {}", self.text),
                    format!("<hash> # {}", self.hash),
                    format!("<cash> $ {}", self.cash),
                ]; self.say_to_all(lineouts);
            }
            "w" | "W" => { let l = format!("<word> ! {}", self.word); self.say(l); }
            "e" | "E" => { let l = format!("<hash> # {}", self.hash); self.say(l); }
            //"r" | "R" => { let l = format!("<> ! {}", self.word); self.say(l); }

            "a" | "A" => { let l = format!("<a..z> @ {}", self.zif.atoz_str()); self.say(l); }
            //"s" | "S" => { let l = format!("<> ! {}", self.word); self.say(l); }
            "d" | "D" => { let l = format!("<cash> $ {}", self.cash); self.say(l); }
            "f" | "F" => {  }

            "z" | "Z" => {
                let lineout = vec![
                    format!("<hash> # {}", self.hash),
                    format!("<cash> $ {}", self.cash),
                ]; self.say_to_all(lineout);
            }
            "x" | "X" => { let l = format!("<text> ! {}", self.text); self.say(l); }
            "c" | "C" => { let l = format!("<text> ! {}", self.text); self.say(l); }
            "v" | "V" => { self.zif.mode = self.zif.mode.next(); self.change_mode(); }

            "b" | "B" => {  self.zif.mode.swap_vmode_bmode(); self.change_mode(); }
            "n" | "N" => { self.zif.mode.swap_bmode_imode(); self.change_mode(); }
            "m" | "M" => {
                self.zif.mono = !self.zif.mono;
                self.both();
                let l = format!("<mono> - {}", self.zif.mono);
                self.say(l);
            }

            "t" | "T" => { let t = self.zif.tableau(); self.say_to_all(t); }
            "y" | "Y" => { let t = self.zif.caesar_salad(&self.cash); self.say_to_all(t); }
            "u" | "U" => { let t = self.zif.caesar_salad(&self.hash); self.say_to_all(t); }
            "i" | "I" => { let t = self.zif.caesar_salad(&self.text); self.say_to_all(t); }
            "o" | "O" => { let t = self.zif.caesar_salad(&self.word); self.say_to_all(t); }
            "p" | "P" => { let t = self.zif.caesar_salad(&self.zif.atoz_str()); self.say_to_all(t); }
            _ => self.say("<void> ~ ..."),
        }
    }

    pub fn change_mode(& mut self) {
        self.both();
        let l = format!("<mode> ~ {} {}", self.zif.mode.name(), self.zif.mode.new()); // tag() ??
        self.say(l);
    }

    pub fn operand(&self, sr: &str) -> String {
        let mut it = sr.chars();
        match (it.next(), it.next()) {
            (Some(c), None) => self.field_attache(c).unwrap_or_else(|| clean_text(sr)),
            _ => clean_text(sr),
        }
    }

    // commands
    //
    pub fn com_arithmetic(&mut self, arg: &str) {
        let split = arg.char_indices().skip(1).find(|&(_, rc)| rc == '+' || rc == '-');
        let Some((ri, rop)) = split else {
            self.say("<help> - '=&+!' or '=THIS+THAT'");
            return;
        };
        let (rl, rr) = arg.split_at(ri);
        let ra = self.operand(rl.trim());
        let rb = self.operand(rr[1..].trim());
        if ra.is_empty() || rb.is_empty() { self.say("<eror> ~ no operation"); return; }
        let calc = self.zif.arith(&ra, &rb, rop == '+');
        let mode = self.zif.pass(&ra, &rb, true, None);
        let lines = vec![
            format!("<a..b> = {ra} {rop} {rb}"),
            format!("<calc> = {calc}"),
            format!("<mode> ~ {} {mode}", self.zif.mode.new()), // tag() here again
        ];
        self.say_to_all(lines);
    }

    pub fn com_crib(&mut self, arg: &str) {
        if self.zif.mono {
            self.say("<eror> ~ cannot crib drag on monoalphabetic");
            return;
        }
        let (full, arg) = match arg.strip_prefix('*') {
            Some(rest) => (true, rest.trim()),
            None => (false, arg),
        };
        let crib = match arg {
            "&" | "!" | "@" | "#" | "$" =>
                self.field_attache(arg.chars().next().unwrap_or(' ')).unwrap_or_default(),
            lit => clean(lit),
        };
        if crib.is_empty() { self.say("<eror> ~ no crib set"); return; }
        let key_len = self.zif.letters_used(&self.word).chars().count();
        let limit = if full { None } else { Some(key_len) };
        if limit == Some(0) {
            self.say("<eror> ~ no key letters to drag across the text, set '!' or use '**' ");
            return;
        }
        let rows = self.zif.drag_cribs(&self.text, &crib, limit, &self.pad);
        if rows.is_empty() { self.say("<eror> ~ crib size overflows text size>"); }
        self.say_to_all(rows);
    }

    pub fn com_rot(&mut self, arg: &str, left: bool) {
        let (src, key_rot) = match arg {
            "&" => (self.text.clone(), false),
            "!" => (self.word.clone(), true),
            "@" => (self.zif.atoz_str(), false),
            "#" => (self.hash.clone(), false),
            "$" => (self.cash.clone(), false),
            lit => (clean_text(lit), false),
        };
        let rows = self.zif.line_rotation(&src, &self.word, &self.text, left, rotate_key, self.lead);
        if rows.is_empty() { self.say("<eror> ~ unable to rotate"); }
        self.say_to_all(rows);
    }

    pub fn com_save(&mut self, arg: &str) {
        let mut ra = arg.split_whitespace();
        let (Some(name), Some(sym)) = (ra.next(), ra.next().and_then(|f| f.chars().next())) else {
            self.say("<help> - ';mytext &' will write '&' to presets");
            return;
        };
        let Some(value) = self.field_attache(sym) else {
            self.say(format!("<eror> ~ {sym} cannot be parsed"));
            return;
        };
        let msg = match self.store.append(name, sym, &value, self.spare_dir.as_deref()) {
            Ok(Some(spare)) => format!("<save> ~ {name} {sym} -> {}",
                spare.namefile().unwrap_or_default().to_string_lossy()),
            Ok(None) => format!("<save> - {name} {sym}"),
            Err(e) => format!("<eror> ~ {e}"),
        };
        self.say(msg);
    }

    pub fn com_load(&mut self, arg: &str) -> bool {
        let mut ra = arg.split_whitespace();
        let Some(name) = ra.next() else {
            self.say("<help> - ':mytext' will load from presets");
            return false;
        };
        let rps = self.store.load();
        let Some(i) = find(&rps, name) else {
            self.say(format!("<eror> ~ cannot be found '{name}'"));
            return false;
        };
        let sym = ra.next().and_then(|rs| rs.chars().next()).unwrap_or(rps[i].case);
        if self.field_attachement(sym, &rps[i].spec) {
            self.say(format!("<load> - '{name}' -> '{sym}'"));
            true
        } else {
            self.say(format!("<eror> ~ '{sym}' unavailable"));
            false
        }
    }
}

const MANPAGE: &str = "
adding soon!
";

#[cfg(test)]
mod tests {
    use super::*;

    fn core(tag: &str) -> Core { Core::new(temp_store(tag), None) }

    #[test]
    fn keep_spaces_on_save_load_cycle() {
        let mut ra = core("core_space");
        ra.handle("& red yellow blue green black white");
        ra.handle(";asdfwxyz &");
        ra.handle("& four score and seven years ago");
        ra.handle(":asdfwxyz");
        assert_eq!(ra.text, "RED YELLOW BLUE GREEN BLACK WHITE");
    }

    #[test]
    fn change_to_mono_will_alter_methods() {
        let mut ra = core("core_mono");
        ra.handle("& HELLO, WORLD");
        let raxz = ra.hash.clone();
        ra.handle("m");
        assert_eq!(ra.hash, raxz);
        assert_eq!(ra.hash, "ITSSG, VGKSR");
    }

    //#[test]
    //fn quit_
}
