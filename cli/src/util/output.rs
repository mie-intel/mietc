use anstyle::{AnsiColor, Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

/// Applies the verdict color scheme: AC green, WA red, everything else yellow.
pub struct Painter {
    enabled: bool,
}

impl Painter {
    pub fn new(choice: ColorChoice) -> Painter {
        let enabled = match choice {
            ColorChoice::Always => true,
            ColorChoice::Never => false,
            ColorChoice::Auto => {
                anstream::AutoStream::choice(&std::io::stdout()) != anstream::ColorChoice::Never
            }
        };
        Painter { enabled }
    }

    fn paint(&self, style: Style, text: &str) -> String {
        if self.enabled {
            format!("{style}{text}{style:#}")
        } else {
            text.to_string()
        }
    }

    pub fn verdict(&self, v: &str) -> String {
        let color = if v.starts_with("AC") {
            AnsiColor::Green
        } else if v.starts_with("WA") {
            AnsiColor::Red
        } else {
            AnsiColor::Yellow
        };
        self.paint(Style::new().fg_color(Some(color.into())), v)
    }

    pub fn status_ok(&self) -> String {
        self.paint(Style::new().fg_color(Some(AnsiColor::Green.into())), "ok")
    }

    pub fn warn(&self, text: &str) -> String {
        self.paint(Style::new().fg_color(Some(AnsiColor::Yellow.into())), text)
    }

    pub fn error(&self, text: &str) -> String {
        self.paint(Style::new().bold().fg_color(Some(AnsiColor::Red.into())), text)
    }

    pub fn status_mismatch(&self) -> String {
        self.paint(Style::new().bold().fg_color(Some(AnsiColor::Red.into())), "MISMATCH")
    }
}

/// Visible width of a string, ignoring ANSI escapes.
pub fn visible_width(s: &str) -> usize {
    anstream::adapter::strip_str(s).to_string().chars().count()
}

pub struct Table {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(headers: &[&str]) -> Table {
        Table { headers: headers.iter().map(|h| h.to_string()).collect(), rows: Vec::new() }
    }

    pub fn row(&mut self, cells: Vec<String>) {
        self.rows.push(cells);
    }

    pub fn render(&self) -> String {
        let mut widths: Vec<usize> = self.headers.iter().map(|h| visible_width(h)).collect();
        for r in &self.rows {
            for (i, c) in r.iter().enumerate() {
                widths[i] = widths[i].max(visible_width(c));
            }
        }
        let line = |cells: &[String]| {
            let mut out = String::new();
            for (i, c) in cells.iter().enumerate() {
                out.push_str(c);
                if i + 1 < cells.len() {
                    out.push_str(&" ".repeat(widths[i] - visible_width(c) + 2));
                }
            }
            out.push('\n');
            out
        };
        let mut out = line(&self.headers);
        for r in &self.rows {
            out.push_str(&line(r));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_colors() {
        let p = Painter::new(ColorChoice::Always);
        assert!(p.verdict("AC").contains("\x1b[32m"));
        assert!(p.verdict("WA").contains("\x1b[31m"));
        for v in ["TLE", "RTE", "MLE", "CE", "?"] {
            assert!(p.verdict(v).contains("\x1b[33m"), "{v} should be yellow");
        }
        assert_eq!(Painter::new(ColorChoice::Never).verdict("AC"), "AC");
    }

    #[test]
    fn status_styles() {
        let p = Painter::new(ColorChoice::Always);
        assert!(p.status_ok().contains("\x1b[32m"));
        assert!(p.status_mismatch().contains("\x1b[1m"));
        assert!(p.status_mismatch().contains("MISMATCH"));
    }

    #[test]
    fn table_aligns_ignoring_ansi() {
        let p = Painter::new(ColorChoice::Always);
        let mut t = Table::new(&["solution", "got"]);
        t.row(vec!["a.cpp".into(), p.verdict("AC")]);
        t.row(vec!["longer.cpp".into(), "WA".into()]);
        let out = t.render();
        let lines: Vec<&str> = out.lines().collect();
        let strip = |s: &str| String::from_utf8(anstream::adapter::strip_bytes(s.as_bytes()).into_vec()).unwrap();
        let col = |l: &str| strip(l).rfind(' ').unwrap() + 1;
        assert_eq!(col(lines[1]), col(lines[2]));
        assert_eq!(col(lines[0]), col(lines[2]));
    }
}
