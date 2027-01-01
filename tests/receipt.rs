use std::io::Read;
use std::net::TcpListener;
use std::process::Command;

use receiptmark::{Align, Block, Logo, Paper, Receipt, escpos, parse, parse_with, svg, text};

fn receipt(source: &str) -> Receipt {
    parse(source).unwrap()
}

fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

#[test]
fn values_line_up_on_the_right() {
    let out = text(&receipt("Latte | 7.00\nTea | 12.50"), Paper::MM58);
    for line in out.lines() {
        assert_eq!(line.len(), 32);
    }
    assert!(out.starts_with("Latte   ") && out.ends_with(" 12.50\n"));
}

#[test]
fn long_item_names_wrap_and_never_touch_the_price() {
    let out = text(&receipt("1 x Banana pancake with coconut syrup | 5.50"), Paper::MM58);
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines, ["1 x Banana pancake with     5.50", "coconut syrup"]);
}

#[test]
fn no_line_is_wider_than_the_paper() {
    let source = "# A very long shop name that needs wrapping\n^ centered text that is also far too long for it\n\
                  > right\nx | a value that is much too long to share a line\nsupercalifragilisticexpialidocious-and-more";
    for columns in 16..=64 {
        let out = text(&receipt(source), Paper::with_columns(columns).unwrap());
        assert!(
            out.lines().all(|line| line.chars().count() <= columns),
            "{columns}\n{out}"
        );
    }
}

#[test]
fn alignment_and_bold_are_read() {
    let blocks = receipt("^ **Hi**\n> there\n**TOTAL | 5**").blocks;
    assert_eq!(
        blocks,
        [
            Block::Text {
                text: "Hi".into(),
                align: Align::Center,
                bold: true
            },
            Block::Text {
                text: "there".into(),
                align: Align::Right,
                bold: false
            },
            Block::Columns {
                left: "TOTAL".into(),
                right: "5".into(),
                bold: true
            },
        ]
    );
}

#[test]
fn a_backslash_prints_markup_as_text() {
    assert_eq!(
        text(&receipt("\\[cut] | # not markup"), Paper::MM58),
        "[cut] | # not markup\n"
    );
}

#[test]
fn mistakes_name_the_line() {
    for (source, line, part) in [
        ("ok\n[qrr] x", 2, "unknown command [qrr]"),
        ("[qr]", 1, "needs the text"),
        ("\n\n[feed] 99", 3, "1 to 20"),
        ("[cut", 1, "closing bracket"),
    ] {
        let error = parse(source).unwrap_err();
        assert_eq!(error.line, line);
        assert!(error.message.contains(part), "{error}");
    }
    assert!(parse(&format!("[qr] {}", "x".repeat(5000))).is_err());
}

#[test]
fn printer_commands_are_correct() {
    let out = escpos(&receipt("# HI\n[drawer]\n[cut]"), Paper::MM58);
    assert!(out.starts_with(b"\x1b@"));
    assert!(contains(&out, b"\x1d!\x11HI\n\x1d!\x00"));
    assert!(contains(&out, b"\x1bp\x00\x19\xfa"));
    assert!(out.ends_with(b"\x1dV\x42\x00"));
}

#[test]
fn qr_length_includes_its_header() {
    let data = "x".repeat(300);
    let out = escpos(&receipt(&format!("[qr] {data}")), Paper::MM58);
    let size = 303u16.to_le_bytes();
    let mut expected = vec![0x1d, b'(', b'k', size[0], size[1], 49, 80, 48];
    expected.extend(data.as_bytes());
    assert!(contains(&out, &expected));
}

#[test]
fn text_cannot_smuggle_printer_commands() {
    let hidden = "Tea\u{1b}p\u{0}\u{1d}V";
    let built = Receipt {
        blocks: vec![Block::Text {
            text: hidden.into(),
            align: Align::Left,
            bold: false,
        }],
    };
    for receipt in [receipt(hidden), built] {
        assert_eq!(escpos(&receipt, Paper::MM58), b"\x1b@TeapV\n");
        assert!(!svg(&receipt, Paper::MM58).contains('\u{1b}'));
    }
}

#[test]
fn accents_become_plain_letters_on_the_printer() {
    assert_eq!(
        escpos(&receipt("Café “crème” 2 × 茶"), Paper::MM58),
        b"\x1b@Cafe \"creme\" 2 x ?\n"
    );
}

#[test]
fn svg_escapes_text() {
    let out = svg(&receipt("<script> & co"), Paper::MM58);
    assert!(out.contains("&lt;script&gt; &amp; co") && !out.contains("<script>"));
}

#[test]
fn prints_over_the_network() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let printer = std::thread::spawn(move || {
        let mut received = Vec::new();
        listener.accept().unwrap().0.read_to_end(&mut received).unwrap();
        received
    });

    let status = Command::new(env!("CARGO_BIN_EXE_receiptmark"))
        .args(["print", "examples/coffee.receipt", "--to", &address])
        .status()
        .unwrap();
    assert!(status.success());

    let source = std::fs::read_to_string("examples/coffee.receipt").unwrap();
    assert_eq!(printer.join().unwrap(), escpos(&receipt(&source), Paper::MM58));
}

#[test]
fn wrong_options_are_refused() {
    for args in [
        &["print", "examples/coffee.receipt"][..],
        &["text", "examples/coffee.receipt", "--width", "5"],
        &["text", "missing.receipt"],
        &["frobnicate"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_receiptmark"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stderr.starts_with(b"receiptmark: "));
    }
}

fn png(width: u32, height: u32, color: png::ColorType, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(pixels).unwrap();
    out
}

fn with_logo(picture: &[u8]) -> Receipt {
    parse_with("[logo] shop.png", |name| {
        assert_eq!(name, "shop.png");
        Logo::from_png(picture)
    })
    .unwrap()
}

#[test]
fn logo_dots_reach_the_printer() {
    // Ten dots wide: black, white, then black to the end; the second line is white.
    let mut pixels = vec![0, 255];
    pixels.extend([0; 8]);
    pixels.extend([255; 10]);
    let receipt = with_logo(&png(10, 2, png::ColorType::Grayscale, &pixels));
    assert_eq!(
        escpos(&receipt, Paper::MM58),
        b"\x1b@\x1ba\x01\x1dv0\x00\x02\x00\x02\x00\xbf\xc0\x00\x00\x1ba\x00"
    );
    assert!(svg(&receipt, Paper::MM58).contains("M0 0h1v1h-1zM2 0h8v1h-8z"));
    assert_eq!(text(&receipt, Paper::MM58).trim(), "[LOGO]");
}

#[test]
fn transparent_parts_stay_white() {
    let receipt = with_logo(&png(2, 1, png::ColorType::Rgba, &[0, 0, 0, 0, 0, 0, 0, 255]));
    assert!(contains(
        &escpos(&receipt, Paper::MM58),
        b"\x1dv0\x00\x01\x00\x01\x00\x40"
    ));
}

#[test]
fn large_logos_shrink_to_the_paper() {
    for (width, height, columns, bytes, lines) in
        [(2000, 100, 32, 48, 19), (1000, 1000, 48, 25, 200), (1, 900, 16, 1, 200)]
    {
        let picture = png(
            width,
            height,
            png::ColorType::Grayscale,
            &vec![0; (width * height) as usize],
        );
        let out = escpos(&with_logo(&picture), Paper::with_columns(columns).unwrap());
        assert!(
            contains(&out, &[0x1d, b'v', b'0', 0, bytes, 0, lines, 0]),
            "{width}x{height}"
        );
        assert_eq!(out.len(), 2 + 3 + 8 + usize::from(bytes) * usize::from(lines) + 3);
    }
}

#[test]
fn grey_keeps_its_tone() {
    let out = escpos(
        &with_logo(&png(80, 80, png::ColorType::Grayscale, &[128; 6400])),
        Paper::MM58,
    );
    let black: u32 = out[13..out.len() - 3].iter().map(|byte| byte.count_ones()).sum();
    assert!((2900..3500).contains(&black), "{black}");
}

#[test]
fn logo_mistakes_name_the_line() {
    assert!(parse("[logo] shop.png").is_err());
    for (source, part) in [("ok\n[logo]", "needs a PNG"), ("ok\n[logo] x", "not a readable PNG")] {
        let error = parse_with(source, |_| Logo::from_png(b"GIF89a")).unwrap_err();
        assert_eq!(error.line, 2);
        assert!(error.message.contains(part), "{error}");
    }
}

#[test]
fn the_command_finds_logos_next_to_the_receipt() {
    let output = Command::new(env!("CARGO_BIN_EXE_receiptmark"))
        .args(["text", "examples/restaurant.receipt"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().contains("[LOGO]"));
}
