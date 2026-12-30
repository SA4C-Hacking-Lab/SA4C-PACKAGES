//! HTML helpers: auto-close tags, Tab expansion (`h1` -> `<h1></h1>`), `</` completion.
use crate::editor::Editor;

const TAGS: &str = "html head body title style script div span header footer nav main section article aside h1 h2 h3 h4 h5 h6 p a ul ol li table thead tbody tr th td form button label select option textarea video audio canvas b i u s em strong small big code pre blockquote iframe svg center font figure figcaption details summary";
const VOID: &str = "area base br col embed hr img input link meta source track wbr param";

const SKELETON: [&str; 2] = [
    "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n    <meta charset=\"UTF-8\">\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n    <title>Document</title>\n</head>\n<body>\n    ",
    "\n</body>\n</html>",
];

fn has(list: &str, w: &str) -> bool { list.split(' ').any(|t| t.eq_ignore_ascii_case(w)) }
pub fn is_void(w: &str) -> bool { has(VOID, w) }
fn name_of(s: &str) -> String { s.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == ':').collect() }

/// The tag name if typing `>` after `before` finishes an opening tag that needs a closer.
pub fn opened_tag(before: &str, any_name: bool) -> Option<String> {
    let seg = &before[before.rfind('<')? + 1..];
    if !seg.starts_with(|c: char| c.is_ascii_alphabetic()) || seg.ends_with('/') || seg.contains('>') { return None; }
    if seg.matches('"').count() % 2 == 1 || seg.matches('\'').count() % 2 == 1 { return None; }
    let name = name_of(seg);
    let rest = &seg[name.len()..];
    if !(rest.is_empty() || rest.starts_with(char::is_whitespace)) || is_void(&name) { return None; }
    (any_name || has(TAGS, &name)).then_some(name)
}

/// The innermost tag still open at the end of `text`.
pub fn unclosed(text: &str) -> Option<String> {
    let mut stack: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        if let Some(c) = rest.strip_prefix("!--") { rest = c.find("-->").map(|j| &c[j + 3..]).unwrap_or(""); continue; }
        let closing = rest.starts_with('/');
        let name = name_of(if closing { &rest[1..] } else { rest });
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) { continue; }
        let Some(end) = rest.find('>') else { break };
        if closing {
            if let Some(p) = stack.iter().rposition(|t| t.eq_ignore_ascii_case(&name)) { stack.truncate(p); }
        } else if !is_void(&name) && !rest[..end].ends_with('/') { stack.push(name); }
    }
    stack.pop()
}

impl Editor {
    fn any_tag_name(&self) -> bool {
        self.bi().path.as_ref().and_then(|p| p.extension()).and_then(|e| e.to_str()).map_or(false, |e| matches!(e, "xml" | "svg" | "vue"))
    }

    /// Returns true if the key was fully handled.
    pub fn markup_type(&mut self, c: char) -> bool {
        if self.bi().lang.name != "html" || !self.cfg.auto_pairs || self.bi().selection().is_some() { return false; }
        let (r, col) = self.bi().cursor;
        let line = &self.bi().lines[r];
        let before: String = line[..col].iter().collect();
        let after: String = line[col..].iter().collect();
        if c == '>' {
            let Some(name) = opened_tag(&before, self.any_tag_name()) else { return false };
            if after.starts_with(&format!("</{name}>")) { return false; }
            self.b().break_group();
            self.insert_text(&format!("></{name}>"));
            self.set_cursor((r, col + 1), false);
            return true;
        }
        if c == '/' && before.ends_with('<') {
            let mut text: String = self.bi().lines[..r].iter().map(|l| l.iter().chain(&['\n']).collect::<String>()).collect();
            text.push_str(&before[..before.len() - 1]);
            let Some(name) = unclosed(&text) else { return false };
            self.insert_text(&format!("/{name}>"));
            return true;
        }
        false
    }

    /// Expands the word before the cursor into a tag. Returns false if there is nothing to expand.
    pub fn expand_tag(&mut self) -> bool {
        if self.bi().lang.name != "html" || self.bi().selection().is_some() { return false; }
        let (r, col) = self.bi().cursor;
        let line = &self.bi().lines[r];
        let mut s = col;
        while s > 0 && (line[s - 1].is_ascii_alphanumeric() || line[s - 1] == '!') { s -= 1; }
        if s == col || (s > 0 && !line[s - 1].is_whitespace() && line[s - 1] != '>') { return false; }
        let word: String = line[s..col].iter().collect();
        let before: String = line[..s].iter().collect();
        // Not inside `<tag attr …`.
        if before.rfind('<') > before.rfind('>') { return false; }
        let indent: String = line.iter().take_while(|c| c.is_whitespace()).collect();
        let (head, tail) = match word.as_str() {
            "!" => (SKELETON[0].to_string(), SKELETON[1].to_string()),
            "a" => ("<a href=\"".into(), "\"></a>".into()),
            "img" => ("<img src=\"".into(), "\" alt=\"\">".into()),
            "input" => ("<input type=\"".into(), "\">".into()),
            "link" => ("<link rel=\"stylesheet\" href=\"".into(), "\">".into()),
            "meta" => ("<meta name=\"".into(), "\" content=\"\">".into()),
            w if is_void(w) => (format!("<{w}>"), String::new()),
            w if has(TAGS, w) => (format!("<{w}>"), format!("</{w}>")),
            _ => return false,
        };
        let pad = |t: &str| t.replace('\n', &format!("\n{indent}"));
        self.b().break_group();
        self.b().delete((r, s), (r, col));
        self.b().cursor = (r, s);
        self.insert_text(&pad(&head));
        let at = self.bi().cursor;
        self.insert_text(&pad(&tail));
        self.set_cursor(at, false);
        self.b().break_group();
        true
    }
}
