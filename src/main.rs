use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::Command;
use std::thread;

#[derive(Debug, Default, PartialEq, Eq)]
struct RawWorktree {
    path: String,
    head: String,
    branch: Option<String>,
    bare: bool,
}

struct RowData {
    marker: String,
    branch: StyledText,
    status: StyledText,
    ahead_behind: StyledText,
    age: String,
    path: String,
}

#[derive(Clone)]
struct Span {
    text: String,
    ansi: &'static str,
}

#[derive(Clone)]
struct StyledText {
    spans: Vec<Span>,
}

impl StyledText {
    fn single(text: impl Into<String>, ansi: &'static str) -> Self {
        Self {
            spans: vec![Span {
                text: text.into(),
                ansi,
            }],
        }
    }

    fn plain(text: impl Into<String>) -> Self {
        Self::single(text, "")
    }

    fn display_width(&self) -> usize {
        self.spans.iter().map(|s| s.text.chars().count()).sum()
    }

    fn render(&self, color: bool) -> String {
        if !color {
            return self.spans.iter().map(|s| s.text.as_str()).collect();
        }
        let mut out = String::new();
        for span in &self.spans {
            if span.ansi.is_empty() {
                out.push_str(&span.text);
            } else {
                out.push_str(span.ansi);
                out.push_str(&span.text);
                out.push_str("\x1b[0m");
            }
        }
        out
    }
}

const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BOLD_GREEN: &str = "\x1b[1;32m";
const BOLD_YELLOW: &str = "\x1b[1;33m";
const BOLD_CYAN: &str = "\x1b[1;36m";

fn git(args: &[&str], cwd: Option<&Path>) -> String {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    match cmd.output() {
        Ok(out) if out.status.success() => {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
        _ => String::new(),
    }
}

fn parse_worktrees(porcelain: &str) -> Vec<RawWorktree> {
    let mut trees = Vec::new();
    let mut cur: Option<RawWorktree> = None;

    for line in porcelain.lines() {
        if line.is_empty() {
            if let Some(wt) = cur.take() {
                trees.push(wt);
            }
            continue;
        }
        let wt = cur.get_or_insert_with(RawWorktree::default);
        let (key, val) = match line.split_once(' ') {
            Some((k, v)) => (k, v),
            None => (line, ""),
        };
        match key {
            "worktree" => wt.path = val.to_string(),
            "HEAD" => wt.head = val.to_string(),
            "branch" => wt.branch = Some(val.to_string()),
            "bare" => wt.bare = true,
            _ => {}
        }
    }
    if let Some(wt) = cur {
        trees.push(wt);
    }
    trees
}

fn shorten_home(path: &str, home: Option<&str>) -> String {
    if let Some(h) = home {
        if !h.is_empty() {
            if let Some(rest) = path.strip_prefix(h) {
                return format!("~{rest}");
            }
        }
    }
    path.to_string()
}

fn build_row(wt: &RawWorktree, here: &str, home: Option<&str>) -> RowData {
    let cwd = Path::new(&wt.path);

    let branch = if wt.bare {
        StyledText::single("(bare)", DIM)
    } else if let Some(ref b) = wt.branch {
        let name = b.strip_prefix("refs/heads/").unwrap_or(b);
        StyledText::single(name, BOLD_GREEN)
    } else {
        let short_head: String = wt.head.chars().take(7).collect();
        StyledText::single(format!("detached @ {short_head}"), YELLOW)
    };

    let (dirty, ab_raw, age_raw) = thread::scope(|s| {
        let h_dirty = s.spawn(|| git(&["status", "--porcelain"], Some(cwd)));
        let h_ab = s.spawn(|| git(&["rev-list", "--left-right", "--count", "HEAD...@{u}"], Some(cwd)));
        let h_age = s.spawn(|| git(&["log", "-1", "--format=%cr"], Some(cwd)));
        (
            h_dirty.join().unwrap_or_default(),
            h_ab.join().unwrap_or_default(),
            h_age.join().unwrap_or_default(),
        )
    });

    let status = if dirty.is_empty() {
        StyledText::single("✓ clean", GREEN)
    } else {
        let count = dirty.lines().count();
        StyledText::single(format!("✗ {count} changed"), RED)
    };

    let ab_parts: Vec<&str> = ab_raw.split_whitespace().collect();
    let ahead_behind = if ab_parts.len() == 2 {
        StyledText {
            spans: vec![
                Span {
                    text: format!("↑{}", ab_parts[0]),
                    ansi: GREEN,
                },
                Span {
                    text: " ".to_string(),
                    ansi: "",
                },
                Span {
                    text: format!("↓{}", ab_parts[1]),
                    ansi: RED,
                },
            ],
        }
    } else {
        StyledText::single("-", DIM)
    };

    let age = if age_raw.is_empty() {
        "-".to_string()
    } else {
        age_raw
    };

    let marker = if wt.path == here {
        "*".to_string()
    } else {
        String::new()
    };

    let path = shorten_home(&wt.path, home);

    RowData {
        marker,
        branch,
        status,
        ahead_behind,
        age,
        path,
    }
}

fn style_border(s: &str, color: bool) -> String {
    if color {
        format!("{DIM}{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

fn render_table(rows: &[RowData], color: bool) -> String {
    let headers = ["", "Branch", "Status", "Ahead/Behind", "Last commit", "Path"];
    let mut widths: [usize; 6] = headers.map(|h| h.chars().count());

    let table_rows: Vec<[StyledText; 6]> = rows
        .iter()
        .map(|r| {
            [
                if r.marker.is_empty() {
                    StyledText::plain("")
                } else {
                    StyledText::single(&r.marker, BOLD_YELLOW)
                },
                r.branch.clone(),
                r.status.clone(),
                r.ahead_behind.clone(),
                StyledText::plain(&r.age),
                StyledText::single(&r.path, DIM),
            ]
        })
        .collect();

    for row in &table_rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.display_width());
        }
    }

    let mut out = String::new();

    // Top border: ┏━━━┳━━━┓
    out.push_str(&draw_rule(&widths, "┏", "━", "┳", "┓", color));
    out.push('\n');

    // Header row: ┃ ... ┃
    let header_cells: [StyledText; 6] = headers.map(|h| StyledText::single(h, BOLD_CYAN));
    out.push_str(&draw_row(&header_cells, &widths, "┃", color));
    out.push('\n');

    // Header separator: ┡━━━╇━━━┩
    out.push_str(&draw_rule(&widths, "┡", "━", "╇", "┩", color));
    out.push('\n');

    // Body rows: │ ... │
    for row in &table_rows {
        out.push_str(&draw_row(row, &widths, "│", color));
        out.push('\n');
    }

    // Bottom border: └───┴───┘
    out.push_str(&draw_rule(&widths, "└", "─", "┴", "┘", color));
    out.push('\n');

    out
}

fn draw_rule(
    widths: &[usize; 6],
    left: &str,
    fill: &str,
    mid: &str,
    right: &str,
    color: bool,
) -> String {
    let mut line = String::from(left);
    for (i, &w) in widths.iter().enumerate() {
        for _ in 0..(w + 2) {
            line.push_str(fill);
        }
        if i + 1 < widths.len() {
            line.push_str(mid);
        }
    }
    line.push_str(right);
    style_border(&line, color)
}

fn draw_row(cells: &[StyledText; 6], widths: &[usize; 6], sep: &str, color: bool) -> String {
    let border_sep = style_border(sep, color);
    let mut line = String::new();
    line.push_str(&border_sep);
    for (i, cell) in cells.iter().enumerate() {
        let pad = widths[i].saturating_sub(cell.display_width());
        line.push(' ');
        line.push_str(&cell.render(color));
        for _ in 0..pad {
            line.push(' ');
        }
        line.push(' ');
        line.push_str(&border_sep);
    }
    line
}

fn should_use_color() -> bool {
    if env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if let Some(val) = env::var_os("FORCE_COLOR") {
        if !val.is_empty() && val != "0" {
            return true;
        }
    }
    io::stdout().is_terminal()
}

fn main() {
    let porcelain = git(&["worktree", "list", "--porcelain"], None);
    let trees = parse_worktrees(&porcelain);
    if trees.is_empty() {
        println!("Not a git repo.");
        return;
    }

    let here = git(&["rev-parse", "--show-toplevel"], None);
    let home = env::var("HOME").ok();

    let rows: Vec<RowData> = thread::scope(|s| {
        let handles: Vec<_> = trees
            .iter()
            .map(|t| s.spawn(|| build_row(t, &here, home.as_deref())))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("worker thread panicked"))
            .collect()
    });

    let rendered = render_table(&rows, should_use_color());
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(rendered.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_worktrees() {
        let input = "\
worktree /Users/me/repo
HEAD 1234567890abcdef
branch refs/heads/main

worktree /Users/me/repo-bare
bare

worktree /Users/me/repo-detached
HEAD abcdef1234567890
detached
";
        let parsed = parse_worktrees(input);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].path, "/Users/me/repo");
        assert_eq!(parsed[0].branch.as_deref(), Some("refs/heads/main"));
        assert!(!parsed[0].bare);
        assert!(parsed[1].bare);
        assert_eq!(parsed[2].branch, None);
        assert_eq!(parsed[2].head, "abcdef1234567890");
    }

    #[test]
    fn test_shorten_home() {
        assert_eq!(
            shorten_home("/Users/sayan/Documents/wt", Some("/Users/sayan")),
            "~/Documents/wt"
        );
        assert_eq!(
            shorten_home("/tmp/wt", Some("/Users/sayan")),
            "/tmp/wt"
        );
    }

    #[test]
    fn test_render_table_plain() {
        let rows = vec![RowData {
            marker: "*".to_string(),
            branch: StyledText::single("main", BOLD_GREEN),
            status: StyledText::single("✓ clean", GREEN),
            ahead_behind: StyledText {
                spans: vec![
                    Span { text: "↑0".to_string(), ansi: GREEN },
                    Span { text: " ".to_string(), ansi: "" },
                    Span { text: "↓0".to_string(), ansi: RED },
                ],
            },
            age: "2 minutes ago".to_string(),
            path: "~/Documents/wt".to_string(),
        }];
        let out = render_table(&rows, false);
        assert!(out.contains("┏━━━┳"));
        assert!(out.contains("┃ * │") == false);
        assert!(out.contains("│ * │ main   │ ✓ clean │ ↑0 ↓0        │ 2 minutes ago │ ~/Documents/wt │"));
        assert!(out.contains("└───┴"));
    }
}
