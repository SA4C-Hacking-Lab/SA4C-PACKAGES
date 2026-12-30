//! As-you-type suggestions: language words first, then words already in the file.
use crate::editor::Editor;
use crate::util::is_word;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

const MAX: usize = 6;

pub struct Suggest { pub items: Vec<String>, pub sel: usize, pub start: (usize, usize) }

fn words(lang: &str) -> &'static str {
    match lang {
        "python" => "print input len range str int float list dict set tuple open enumerate zip map filter sorted sum min max abs type isinstance super self def class return import from as if elif else for while break continue pass try except finally raise with lambda yield async await global nonlocal True False None and or not in is append format join split strip replace",
        "javascript" | "typescript" => "console log document window function return const let var if else for while switch case break continue new class extends constructor this super import export from default async await try catch finally throw typeof instanceof null undefined true false Promise Array Object String Number Math JSON map filter reduce forEach push length addEventListener getElementById querySelector setTimeout interface type enum implements readonly public private string number boolean",
        "shell" => "echo printf read cd pwd ls cat grep sed awk find chmod mkdir touch rm cp mv export local function return exit source if then elif else fi for while until do done case esac in test shift trap sleep curl wget",
        "html" => "html head body title meta link script style div span header footer nav main section article aside h1 h2 h3 p a img ul ol li table tr th td form input button label select option textarea video audio canvas class id href src alt type name value placeholder charset content rel",
        "css" => "color background background-color border border-radius margin padding width height max-width min-height display flex grid position absolute relative fixed top left right bottom font-size font-family font-weight text-align justify-content align-items gap overflow opacity transform transition animation box-shadow z-index cursor none block inline-block center solid",
        "go" => "package import func return var const type struct interface map chan go defer select switch case default break continue for range if else fmt Println Printf Sprintf string int int64 float64 bool byte rune error nil true false make new len cap append panic recover",
        "rust" => "fn let mut const static struct enum impl trait pub use mod crate self Self super match if else for while loop break continue return where async await move ref dyn unsafe println format vec String Vec Option Result Some None Ok Err Box HashMap usize isize i32 i64 u8 u32 u64 f64 bool str unwrap expect clone iter collect push len to_string",
        "cpp" => "include iostream vector string map set algorithm using namespace std cout cin endl int long double float char bool void auto const static class struct public private protected virtual override template typename new delete return if else for while switch case break continue true false nullptr push_back size begin end printf scanf main",
        "c" => "include stdio stdlib string printf scanf malloc free sizeof int long double float char void const static struct typedef enum return if else for while switch case break continue NULL strlen strcpy strcmp main",
        "java" => "public private protected class interface extends implements static final void int long double boolean char String System out println new return if else for while switch case break continue try catch finally throw throws import package this super null true false ArrayList HashMap List Map length",
        "kotlin" => "fun val var class object interface data sealed return if else when for while in is as null true false private public override import package println String Int Long Boolean List Map listOf mutableListOf suspend companion",
        "sql" => "SELECT FROM WHERE INSERT INTO VALUES UPDATE SET DELETE CREATE TABLE DROP ALTER JOIN LEFT INNER ON GROUP BY ORDER HAVING LIMIT DISTINCT COUNT SUM AVG PRIMARY KEY NOT NULL",
        _ => "",
    }
}

impl Editor {
    pub fn update_suggest(&mut self) {
        self.suggest = None;
        let (row, col) = self.bi().cursor;
        let lang = self.bi().lang.name;
        if lang == "plain" || lang == "markdown" || !self.bi().extra.is_empty() { return; }
        let line = &self.bi().lines[row];
        let word = |c: char| is_word(c) || (c == '-' && lang == "css");
        let mut s = col;
        while s > 0 && word(line[s - 1]) { s -= 1; }
        if s == col || line[s].is_ascii_digit() || line.get(col).map_or(false, |c| word(*c)) { return; }
        // Stay quiet inside comments and strings.
        let before: String = line[..s].iter().collect();
        if self.bi().lang.line_comment.map_or(false, |m| before.contains(m)) || before.matches('"').count() % 2 == 1 { return; }
        let typed: String = line[s..col].iter().collect();
        let fits = |w: &str| w.len() > typed.len() && w.starts_with(&typed);
        let mut items: Vec<String> = words(lang).split_whitespace().filter(|w| fits(w)).map(String::from).collect();
        for l in self.bi().lines.iter().take(3000) {
            for w in l.split(|c| !word(*c)) {
                if w.len() < 3 { continue; }
                let w: String = w.iter().collect();
                if fits(&w) && !items.contains(&w) { items.push(w); }
            }
        }
        // A complete word needs no popup: Enter must then start a new line.
        if words(lang).split_whitespace().any(|w| w == typed) { return; }
        items.truncate(MAX);
        if !items.is_empty() { self.suggest = Some(Suggest { items, sel: 0, start: (row, s) }); }
    }

    /// Returns true when the key was used by the popup.
    pub fn suggest_key(&mut self, k: &KeyEvent) -> bool {
        let Some(mut s) = self.suggest.take() else { return false };
        if k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT) { return false; }
        let n = s.items.len();
        match k.code {
            KeyCode::Up => s.sel = (s.sel + n - 1) % n,
            KeyCode::Down => s.sel = (s.sel + 1) % n,
            KeyCode::Esc => return true,
            KeyCode::Enter | KeyCode::Tab => {
                let typed = self.bi().cursor.1 - s.start.1;
                let rest: String = s.items[s.sel].chars().skip(typed).collect();
                self.insert_text(&rest);
                if k.code == KeyCode::Tab { self.expand_tag(); }
                return true;
            }
            _ => return false,
        }
        self.suggest = Some(s);
        true
    }
}
