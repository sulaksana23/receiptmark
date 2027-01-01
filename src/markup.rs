use std::fmt;

use qrcode::QrCode;

use crate::logo::Logo;

/// Where a line sits on the paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// One piece of a receipt, from top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// Large, bold, centered text.
    Title(String),
    Text {
        text: String,
        align: Align,
        bold: bool,
    },
    /// Text on the left with a value, usually a price, on the right.
    Columns {
        left: String,
        right: String,
        bold: bool,
    },
    /// A line across the paper, drawn with this character.
    Rule(char),
    Qr(String),
    /// A centered picture.
    Logo(Logo),
    /// Blank lines.
    Feed(u8),
    Cut,
    /// Opens the cash drawer connected to the printer.
    Drawer,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// The line number, starting at 1.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Read receipt markup that has no pictures.
///
/// This never opens a file, so `[logo]` is an error here. Use [`parse_with`] for that.
pub fn parse(source: &str) -> Result<Receipt, ParseError> {
    parse_with(source, |_| {
        Err("[logo] needs parse_with, which loads the picture".into())
    })
}

/// Read receipt markup, calling `load` with the text after each `[logo]`.
pub fn parse_with(source: &str, mut load: impl FnMut(&str) -> Result<Logo, String>) -> Result<Receipt, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut blocks = Vec::new();

    for (index, line) in source.lines().enumerate() {
        if let Some(block) = parse_line(line, &mut load).map_err(|message| ParseError {
            line: index + 1,
            message,
        })? {
            blocks.push(block);
        }
    }

    Ok(Receipt { blocks })
}

type Load<'a> = &'a mut dyn FnMut(&str) -> Result<Logo, String>;

fn parse_line(line: &str, load: Load) -> Result<Option<Block>, String> {
    // Control characters could carry printer commands, so they never get past this point.
    let line: String = line
        .chars()
        .map(|c| if c == '\t' { ' ' } else { c })
        .filter(|c| !c.is_control())
        .collect();
    let line = line.trim();

    if line.is_empty() {
        return Ok(Some(Block::Feed(1)));
    }
    if line.starts_with("//") {
        return Ok(None);
    }
    if let Some(literal) = line.strip_prefix('\\') {
        return Ok(Some(Block::Text {
            text: literal.to_owned(),
            align: Align::Left,
            bold: false,
        }));
    }
    if let Some(title) = line.strip_prefix("# ") {
        return Ok(Some(Block::Title(title.trim().to_owned())));
    }
    if line.len() >= 3 {
        for mark in ['-', '='] {
            if line.chars().all(|c| c == mark) {
                return Ok(Some(Block::Rule(mark)));
            }
        }
    }
    if line.starts_with('[') {
        return parse_command(line, load).map(Some);
    }

    let (align, rest) = if let Some(rest) = line.strip_prefix("^ ") {
        (Align::Center, rest)
    } else if let Some(rest) = line.strip_prefix("> ") {
        (Align::Right, rest)
    } else {
        (Align::Left, line)
    };
    let (bold, rest) = match rest.trim().strip_prefix("**").and_then(|s| s.strip_suffix("**")) {
        Some(inner) if !inner.is_empty() => (true, inner.trim()),
        _ => (false, rest.trim()),
    };

    if align == Align::Left
        && let Some((left, right)) = rest.rsplit_once('|')
    {
        return Ok(Some(Block::Columns {
            left: left.trim().to_owned(),
            right: right.trim().to_owned(),
            bold,
        }));
    }

    Ok(Some(Block::Text {
        text: rest.to_owned(),
        align,
        bold,
    }))
}

fn parse_command(line: &str, load: Load) -> Result<Block, String> {
    let (name, value) = line[1..]
        .split_once(']')
        .ok_or("this command has no closing bracket; start the line with \\ to print it as text")?;
    let value = value.trim();

    match name {
        "qr" if value.is_empty() => Err("[qr] needs the text to encode, such as [qr] https://example.com".into()),
        "qr" => match QrCode::new(value) {
            Ok(_) => Ok(Block::Qr(value.to_owned())),
            Err(_) => Err("this text is too long for a QR code".into()),
        },
        "logo" if value.is_empty() => Err("[logo] needs a PNG file, such as [logo] shop.png".into()),
        "logo" => load(value).map(Block::Logo),
        "feed" if value.is_empty() => Ok(Block::Feed(1)),
        "feed" => match value.parse() {
            Ok(lines @ 1..=20) => Ok(Block::Feed(lines)),
            _ => Err("[feed] takes a number from 1 to 20".into()),
        },
        "cut" => Ok(Block::Cut),
        "drawer" => Ok(Block::Drawer),
        other => Err(format!(
            "unknown command [{other}]; use qr, logo, feed, cut or drawer, or start the line with \\ to print it as text"
        )),
    }
}
