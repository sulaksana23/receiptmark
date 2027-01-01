use std::fmt::Write;

use qrcode::{Color, QrCode};

use crate::layout::{Paper, Row, rows};
use crate::logo::Raster;
use crate::markup::Receipt;

const CELL: usize = 10;
const LINE: usize = 22;
const MARGIN: usize = 22;
const QR_SIZE: usize = 150;
const TOOTH: usize = 10;

/// The receipt as an SVG picture of the printed paper.
pub fn svg(receipt: &Receipt, paper: Paper) -> String {
    let width = paper.columns() * CELL + MARGIN * 2;
    let mut body = String::new();
    let mut y = MARGIN + 6;

    for row in rows(receipt, paper) {
        match row {
            Row::Title(text) => {
                y += LINE * 2;
                let length = text.chars().count() * CELL * 2;
                let x = (width - length) / 2;
                push_text(
                    &mut body,
                    &text,
                    x,
                    y - 12,
                    length,
                    r#" font-size="32" font-weight="700""#,
                );
            }
            Row::Line { text, bold } => {
                y += LINE;
                let trimmed = text.trim_start();
                let x = MARGIN + (text.chars().count() - trimmed.chars().count()) * CELL;
                let style = if bold { r#" font-weight="700""# } else { "" };
                // Each run of text is placed on its own, so columns line up in any font.
                let mut at = x;
                for run in trimmed.split("  ") {
                    let lead = run.chars().count() - run.trim_start().chars().count();
                    let word = run.trim();
                    if !word.is_empty() {
                        push_text(
                            &mut body,
                            word,
                            at + lead * CELL,
                            y - 6,
                            word.chars().count() * CELL,
                            style,
                        );
                    }
                    at += (run.chars().count() + 2) * CELL;
                }
            }
            Row::Qr(data) => {
                push_qr(&mut body, &data, (width - QR_SIZE) / 2, y + 10);
                y += QR_SIZE + 20;
            }
            Row::Logo(logo) => {
                // A character is 12 dots wide on paper and CELL units wide here.
                let (w, h) = (logo.width * CELL / 12, logo.height * CELL / 12);
                push_logo(&mut body, &logo, (width - w) / 2, y + 6, w, h);
                y += h + 10;
            }
            Row::Cut | Row::Drawer => {}
        }
    }

    let height = y + MARGIN + TOOTH;
    let mut edge = String::new();
    let teeth = width / (TOOTH * 2);
    for tooth in (0..teeth).rev() {
        let left = tooth * width / teeth;
        let middle = left + width / teeth / 2;
        let _ = write!(edge, "L{middle} {}L{left} {height}", height - TOOTH);
    }

    format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" "#,
            r##"font-family="ui-monospace, Menlo, Consolas, 'DejaVu Sans Mono', monospace" font-size="16" fill="#1c1917">"##,
            r##"<path d="M0 0H{w}V{h}{edge}Z" fill="#fffdf8"/>{body}</svg>"##
        ),
        w = width,
        h = height,
        edge = edge,
        body = body
    )
}

fn push_text(out: &mut String, text: &str, x: usize, y: usize, length: usize, style: &str) {
    let _ = write!(
        out,
        r#"<text x="{x}" y="{y}" textLength="{length}" lengthAdjust="spacingAndGlyphs"{style}>{}</text>"#,
        escape(text)
    );
}

fn push_qr(out: &mut String, data: &str, x: usize, y: usize) {
    let Ok(code) = QrCode::new(data) else {
        return;
    };
    let modules = code.width();
    let mut path = String::new();
    for (index, color) in code.to_colors().into_iter().enumerate() {
        if color == Color::Dark {
            let _ = write!(path, "M{} {}h1v1h-1z", index % modules, index / modules);
        }
    }
    let _ = write!(
        out,
        r#"<svg x="{x}" y="{y}" width="{QR_SIZE}" height="{QR_SIZE}" viewBox="0 0 {modules} {modules}" shape-rendering="crispEdges"><path d="{path}"/></svg>"#
    );
}

fn push_logo(out: &mut String, logo: &Raster, x: usize, y: usize, width: usize, height: usize) {
    let mut path = String::new();
    for (row, line) in logo.dots.chunks(logo.width).enumerate() {
        let mut start = 0;
        for run in line.chunk_by(|a, b| a == b) {
            if run[0] {
                let _ = write!(path, "M{start} {row}h{0}v1h-{0}z", run.len());
            }
            start += run.len();
        }
    }
    let _ = write!(
        out,
        r#"<svg x="{x}" y="{y}" width="{width}" height="{height}" viewBox="0 0 {} {}"><path d="{path}"/></svg>"#,
        logo.width, logo.height
    );
}

fn escape(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .fold(String::with_capacity(text.len()), |mut out, c| {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                c => out.push(c),
            }
            out
        })
}
