//! Live run/preview pane: for a buffer whose language sae knows how to execute, spawn the
//! matching interpreter — if it's actually installed in this terminal — and stream its output
//! into a side pane next to the editor, instead of a one-shot scratch buffer like `run_shell`.
//!
//! HTML/CSS have no in-terminal renderer (sae is a text UI, not a browser), so those start a tiny
//! local static-file server in the buffer's folder instead and show the URL in the pane — open
//! that in the phone's own browser to see the real rendered page. This is a deliberate, honest
//! limit, not a bug: see `web_server_plan`.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

/// Candidate binaries to try, in order, for a language's runner. `None` means sae has no runner
/// for that language yet (e.g. compiled languages like Rust/C/C++/Java need a build step first).
pub fn runner_for(lang: &str) -> Option<&'static [&'static str]> {
    match lang {
        "python" => Some(&["python3", "python"]),
        "javascript" => Some(&["node"]),
        "typescript" => Some(&["tsx", "ts-node", "deno"]),
        "go" => Some(&["go"]),
        "shell" => Some(&["bash", "sh"]),
        _ => None,
    }
}

pub fn is_web(lang: &str) -> bool { matches!(lang, "html" | "css") }

/// Interpreters that can serve a folder of static files, for HTML/CSS preview.
pub fn web_server_candidates() -> &'static [&'static str] { &["python3", "python"] }

/// True if `name` resolves to a real binary on PATH, in this same shell sae itself runs in.
pub fn which(name: &str) -> bool {
    Command::new("sh").arg("-c").arg(format!("command -v {name} >/dev/null 2>&1")).status().map(|s| s.success()).unwrap_or(false)
}

/// The first of `candidates` that's actually installed, if any.
pub fn find(candidates: &[&'static str]) -> Option<&'static str> {
    candidates.iter().copied().find(|c| which(c))
}

/// Program output as plain text: no colour codes, tabs or carriage returns.
pub fn clean(s: &str) -> String {
    let s = s.trim_end_matches('\r');
    let s = s.rsplit('\r').next().unwrap_or(s);
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\x1b' => if it.next() == Some('[') { while let Some(x) = it.next() { if ('@'..='~').contains(&x) { break; } } },
            '\t' => { let n = 4 - out.chars().count() % 4; out.extend(std::iter::repeat(' ').take(n)); }
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// One running (or just-finished) preview process and the output streamed in from it so far.
pub struct Preview {
    pub visible: bool,
    pub on_left: bool,
    pub width: usize,
    pub title: String,
    pub lines: Vec<String>,
    pub scroll: usize,
    pub follow: bool,
    seen: usize,
    shared: Option<Arc<Mutex<Vec<String>>>>,
    child: Option<Child>,
}

impl Default for Preview {
    fn default() -> Self {
        Preview {
            visible: false, on_left: false, width: 0, title: String::new(), lines: Vec::new(),
            scroll: 0, follow: true, seen: 0, shared: None, child: None,
        }
    }
}

impl Preview {
    pub fn alive(&self) -> bool { self.child.is_some() }

    /// Kills and reaps the current process, if any — off the calling thread, so stopping (or
    /// restarting) a preview never makes the editor itself pause while waiting for the old
    /// process to actually die (it normally does so instantly, but a loaded phone can be slow).
    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            thread::spawn(move || { let _ = c.kill(); let _ = c.wait(); });
        }
        self.shared = None;
    }

    /// Same, but waits on this thread — only for the editor's own shutdown path, where there's no
    /// later moment left for a background thread to finish the kill before the process exits.
    pub fn stop_blocking(&mut self) {
        if let Some(c) = self.child.as_mut() { let _ = c.kill(); let _ = c.wait(); }
        self.child = None;
        self.shared = None;
    }

    /// Spawns `program args...` in `cwd`, merging its stdout and stderr (stderr lines prefixed
    /// `! `) into the pane live as it runs, via two reader threads writing into a shared buffer.
    pub fn start(&mut self, program: &str, args: &[String], cwd: &Path, title: String) {
        self.stop();
        self.title = title;
        self.lines = vec![format!("$ {program} {}", args.join(" "))];
        self.seen = 0;
        self.scroll = 0;
        self.follow = true;
        let shared: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let mut cmd = Command::new(program);
        cmd.args(args).current_dir(cwd).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        match cmd.spawn() {
            Ok(mut child) => {
                if let Some(out) = child.stdout.take() {
                    let s = shared.clone();
                    thread::spawn(move || { for l in BufReader::new(out).lines().flatten() { s.lock().unwrap().push(l); } });
                }
                if let Some(err) = child.stderr.take() {
                    let s = shared.clone();
                    thread::spawn(move || { for l in BufReader::new(err).lines().flatten() { s.lock().unwrap().push(format!("! {l}")); } });
                }
                self.child = Some(child);
                self.shared = Some(shared);
            }
            Err(e) => self.lines.push(format!("! cannot run {program}: {e}")),
        }
    }

    /// Call on every editor tick: copies newly-arrived output into `self.lines` and notices when
    /// the process has exited. Returns whether anything changed (so the caller knows to redraw).
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(s) = &self.shared {
            let guard = s.lock().unwrap();
            if guard.len() > self.seen {
                self.lines.extend(guard[self.seen..].iter().cloned());
                self.seen = guard.len();
                changed = true;
            }
        }
        if let Some(child) = self.child.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                self.lines.push(format!("[exit {}]", status.code().unwrap_or(-1)));
                self.child = None;
                changed = true;
            }
        }
        changed
    }
}
