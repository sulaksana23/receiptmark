use crate::logo::Raster;
use crate::markup::{Align, Block, Receipt};

/// How many characters fit on one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paper {
    columns: usize,
}

impl Paper {
    /// 58 mm paper, 32 characters wide.
    pub const MM58: Paper = Paper { columns: 32 };
    /// 80 mm paper, 48 characters wide.
    pub const MM80: Paper = Paper { columns: 48 };

    /// Any width from 16 to 64 characters. Returns `None` outside that range.
    pub fn with_columns(columns: usize) -> Option<Paper> {
        (16..=64).contains(&columns).then_some(Paper { columns })
    }

    pub fn columns(self) -> usize {
        self.columns
    }
}

impl Default for Paper {
    fn default() -> Self {
        Paper::MM58
    }
}

/// A block after wrapping, shared by every output so they always match.
pub(crate) enum Row {
    Title(String),
    Line { text: String, bold: bool },
    Qr(String),
    Logo(Raster),
    Cut,
    Drawer,
}

pub(crate) fn rows(receipt: &Receipt, paper: Paper) -> Vec<Row> {
    let width = paper.columns;
    let mut rows = Vec::new();

    for block in &receipt.blocks {
        match block {
            // Title letters are twice as wide.
            Block::Title(text) => rows.extend(wrap(text, width / 2).into_iter().map(Row::Title)),
            Block::Text { text, align, bold } => rows.extend(wrap(text, width).into_iter().map(|line| Row::Line {
                text: pad(&line, width, *align),
                bold: *bold,
            })),
            Block::Columns { left, right, bold } => {
                rows.extend(
                    columns(left, right, width)
                        .into_iter()
                        .map(|text| Row::Line { text, bold: *bold }),
                );
            }
            Block::Rule(mark) => rows.push(Row::Line {
                text: mark.to_string().repeat(width),
                bold: false,
            }),
            Block::Qr(data) => rows.push(Row::Qr(data.clone())),
            Block::Logo(logo) => rows.push(Row::Logo(logo.raster(width))),
            Block::Feed(lines) => rows.extend((0..*lines).map(|_| Row::Line {
                text: String::new(),
                bold: false,
            })),
            Block::Cut => rows.push(Row::Cut),
            Block::Drawer => rows.push(Row::Drawer),
        }
    }

    rows
}

/// The receipt as plain text. QR codes appear as their content, logos as `[LOGO]`.
pub fn text(receipt: &Receipt, paper: Paper) -> String {
    let mut out = String::new();

    for row in rows(receipt, paper) {
        let line = match row {
            Row::Title(text) => pad(&text, paper.columns, Align::Center),
            Row::Line { text, .. } => text,
            Row::Qr(data) => format!("[QR] {data}"),
            Row::Logo(_) => pad("[LOGO]", paper.columns, Align::Center),
            Row::Cut | Row::Drawer => continue,
        };
        out.push_str(line.trim_end());
        out.push('\n');
    }

    out
}

fn len(text: &str) -> usize {
    text.chars().count()
}

fn pad(text: &str, width: usize, align: Align) -> String {
    let space = width.saturating_sub(len(text));
    match align {
        Align::Left => text.to_owned(),
        Align::Center => format!("{}{text}", " ".repeat(space / 2)),
        Align::Right => format!("{}{text}", " ".repeat(space)),
    }
}

fn columns(left: &str, right: &str, width: usize) -> Vec<String> {
    let right_width = len(right);
    // A value that would squeeze the text goes on a line of its own.
    if right_width + 1 > width / 2 {
        let mut lines = wrap(left, width);
        lines.extend(
            wrap(right, width)
                .into_iter()
                .map(|line| pad(&line, width, Align::Right)),
        );
        return lines;
    }

    let mut lines = wrap(left, width - right_width - 1);
    let first = &mut lines[0];
    let gap = width - right_width - len(first);
    first.push_str(&" ".repeat(gap));
    first.push_str(right);
    lines
}

/// Break text between words, and inside a word only when it is longer than a line.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];

    for word in text.split_whitespace() {
        let mut word: Vec<char> = word.chars().collect();
        let line = lines.last_mut().expect("there is always a line");
        let used = len(line);

        if used > 0 && used + 1 + word.len() <= width {
            line.push(' ');
            line.extend(word);
            continue;
        }
        if used > 0 {
            lines.push(String::new());
        }
        while word.len() > width {
            let rest = word.split_off(width);
            lines.last_mut().expect("there is always a line").extend(word);
            lines.push(String::new());
            word = rest;
        }
        lines.last_mut().expect("there is always a line").extend(word);
    }

    lines
}
