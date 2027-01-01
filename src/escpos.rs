use crate::layout::{Paper, Row, rows};
use crate::logo::Raster;
use crate::markup::Receipt;

const ESC: u8 = 0x1b;
const GS: u8 = 0x1d;

/// The receipt as ESC/POS commands, ready to send to a thermal printer.
///
/// Printers disagree on character tables, so accented Latin letters lose their
/// accent and other characters outside ASCII print as `?`.
pub fn escpos(receipt: &Receipt, paper: Paper) -> Vec<u8> {
    let mut out = vec![ESC, b'@'];

    for row in rows(receipt, paper) {
        match row {
            Row::Title(text) => {
                out.extend([ESC, b'a', 1, ESC, b'E', 1, GS, b'!', 0x11]);
                push_text(&mut out, &text);
                out.extend([GS, b'!', 0, ESC, b'E', 0, ESC, b'a', 0]);
            }
            Row::Line { text, bold } => {
                if bold {
                    out.extend([ESC, b'E', 1]);
                }
                push_text(&mut out, &text);
                if bold {
                    out.extend([ESC, b'E', 0]);
                }
            }
            Row::Qr(data) => push_qr(&mut out, data.as_bytes()),
            Row::Logo(logo) => push_logo(&mut out, &logo),
            // Feed to the blade, then cut and leave a small bridge.
            Row::Cut => out.extend([GS, b'V', 66, 0]),
            Row::Drawer => out.extend([ESC, b'p', 0, 25, 250]),
        }
    }

    out
}

fn push_text(out: &mut Vec<u8>, text: &str) {
    for c in text.chars() {
        match ascii(c) {
            Some(plain) => out.extend(plain.bytes()),
            // Blocks can be built without the parser, so control characters are dropped here too.
            None if c.is_control() => {}
            None if c.is_ascii() => out.push(c as u8),
            None => out.push(b'?'),
        }
    }
    out.push(b'\n');
}

fn push_qr(out: &mut Vec<u8>, data: &[u8]) {
    let mut function = |body: &[u8]| {
        let size = (body.len() as u16).to_le_bytes();
        out.extend([GS, b'(', b'k', size[0], size[1]]);
        out.extend(body);
    };

    function(&[49, 65, 50, 0]); // model 2
    function(&[49, 67, 6]); // dots per module
    function(&[49, 69, 49]); // medium error correction
    let mut store = vec![49, 80, 48];
    store.extend(data);
    function(&store);

    out.extend([ESC, b'a', 1]);
    out.extend([GS, b'(', b'k', 3, 0, 49, 81, 48]);
    out.extend([b'\n', ESC, b'a', 0]);
}

fn push_logo(out: &mut Vec<u8>, logo: &Raster) {
    let [xl, xh] = (logo.width.div_ceil(8) as u16).to_le_bytes();
    let [yl, yh] = (logo.height as u16).to_le_bytes();

    out.extend([ESC, b'a', 1, GS, b'v', b'0', 0, xl, xh, yl, yh]);
    for line in logo.dots.chunks(logo.width) {
        // Eight dots per byte, the leftmost in the highest bit.
        out.extend(line.chunks(8).map(|dots| {
            dots.iter()
                .enumerate()
                .fold(0, |byte, (index, &black)| byte | u8::from(black) << (7 - index))
        }));
    }
    out.extend([ESC, b'a', 0]);
}

fn ascii(c: char) -> Option<&'static str> {
    Some(match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => "A",
        'è' | 'é' | 'ê' | 'ë' => "e",
        'È' | 'É' | 'Ê' | 'Ë' => "E",
        'ì' | 'í' | 'î' | 'ï' => "i",
        'Ì' | 'Í' | 'Î' | 'Ï' => "I",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => "o",
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => "O",
        'ù' | 'ú' | 'û' | 'ü' => "u",
        'Ù' | 'Ú' | 'Û' | 'Ü' => "U",
        'ç' => "c",
        'Ç' => "C",
        'ñ' => "n",
        'Ñ' => "N",
        '‘' | '’' => "'",
        '“' | '”' => "\"",
        '–' | '—' => "-",
        '×' => "x",
        '\u{a0}' => " ",
        _ => return None,
    })
}
