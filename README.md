# receiptmark

![receiptmark: write a receipt in plain text, preview it, then print it](docs/banner.svg)

[![CI](https://github.com/sulaksana23/receiptmark/actions/workflows/ci.yml/badge.svg)](https://github.com/sulaksana23/receiptmark/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/License-MIT-16a34a)](LICENSE) ![Rust](https://img.shields.io/badge/Rust-1.88%2B-7a3e1d?logo=rust&logoColor=white)

Write a receipt in plain text. Preview it as a picture, or print it on a thermal printer.

<table>
<tr>
<th>You write</th>
<th>You get</th>
</tr>
<tr>
<td valign="top">

```text
# SUNSET COFFEE
^ 12 Beach Road, Bali
^ Table 4
---
Order 1042 | 10:24
Served by Made
---
2 x Iced latte | 7.00
1 x Banana pancake with coconut syrup | 5.50
1 x Fresh orange juice | 3.20
---
Subtotal | 15.70
Service 10% | 1.57
**TOTAL | 17.27**
Cash | 20.00
Change | 2.73
===
^ **Thank you, see you again!**
[qr] https://example.com/r/1042
^ Scan for your receipt
[cut]
```

</td>
<td valign="top"><img src="docs/coffee.svg" width="300" alt="The finished receipt with a large title, aligned prices and a QR code"></td>
</tr>
</table>

Prices line up, long names wrap, and nothing runs off the paper. You can design a receipt without a printer on your desk.

## Try it in the browser

**[Open the playground](https://sulaksana23.github.io/receiptmark/)**: type a receipt and see it at once. Pick 58 or 80 mm paper, add a logo, share a link, save SVG, PNG or printer commands, and in Chrome or Edge send it to a USB or serial thermal printer. It runs the same Rust code as the command line tool, compiled to WebAssembly, and the receipt stays in your browser.

[![Typing a receipt in the playground and seeing it at once](docs/playground.gif)](https://sulaksana23.github.io/receiptmark/)

To run it yourself:

```shell
rustup target add wasm32-unknown-unknown
./web/build.sh
python3 -m http.server -d web
```

## How it works

![Flow: a receipt file is parsed, laid out for the paper width, then written as text, SVG or ESC/POS for a terminal, an image or a printer](docs/flow.svg)

1. **Parse:** each line becomes a title, a row, a QR code or a command. A wrong command stops here, and the error names the line.
2. **Lay out:** prices align to the right and long names wrap to the paper width.
3. **Output:** the same layout becomes text, an SVG picture or printer commands, so the preview has the same line breaks as the print.

## Install

Download a build for Linux, macOS or Windows from the [latest release](https://github.com/sulaksana23/receiptmark/releases/latest), or install with Rust 1.88 or newer:

```shell
cargo install --git https://github.com/sulaksana23/receiptmark
```

## Use it

```shell
# Preview
receiptmark text coffee.receipt
receiptmark svg coffee.receipt -o coffee.svg

# Print to a network printer or a Linux device
receiptmark print coffee.receipt --to 192.168.1.50:9100
receiptmark print coffee.receipt --to /dev/usb/lp0

# Save the raw printer commands
receiptmark escpos coffee.receipt -o coffee.bin
```

`receiptmark text` shows the layout in your terminal:

<img src="docs/terminal.svg" width="380" alt="The coffee receipt shown as plain text in a terminal">

Lines are 32 characters wide, which suits 58 mm paper. For 80 mm paper, add `--width 48`. Use `-` as the file to read from another program.

## Examples

| Laundry ticket, 58 mm | Restaurant bill, 80 mm |
| --- | --- |
| <img src="docs/laundry.svg" width="260" alt="Laundry pickup ticket with a QR code"> | <img src="docs/restaurant.svg" width="374" alt="Restaurant bill on wider paper with a logo, tax and total"> |
| [laundry.receipt](examples/laundry.receipt) | [restaurant.receipt](examples/restaurant.receipt) |

## Markup

| Write | To get |
| --- | --- |
| `# Shop name` | Large, bold, centered title |
| `Latte \| 7.00` | Text on the left, value on the right |
| `^ Thank you` | Centered text |
| `> 10:24` | Right-aligned text |
| `**TOTAL \| 17.27**` | Bold line |
| `---` or `===` | Line across the paper |
| `[qr] https://example.com` | QR code |
| `[logo] shop.png` | Centered PNG picture |
| `[feed] 3` | Blank lines, from 1 to 20 |
| `[cut]` | Cut the paper |
| `[drawer]` | Open the cash drawer |
| `// note` | Comment, not printed |
| `\[cut]` | Print the rest of the line as it is |

If a command is wrong, the error names the line.

A logo's path starts from the receipt's folder. One pixel prints as one dot; larger pictures shrink to fit the paper and to about 25 mm tall. Greys print as a dot pattern, so a black logo on a white or transparent background looks sharpest.

## Use it in Rust

```toml
[dependencies]
receiptmark = { git = "https://github.com/sulaksana23/receiptmark" }
```

```rust
use receiptmark::Paper;

let receipt = receiptmark::parse("# SUNSET COFFEE\n---\n2 x Latte | 7.00")?;

let picture = receiptmark::svg(&receipt, Paper::MM58);
let commands = receiptmark::escpos(&receipt, Paper::MM58);
```

`parse` never opens a file. For receipts with a logo, use `parse_with` and load the picture yourself:

```rust
let receipt = receiptmark::parse_with(source, |name| {
    let bytes = std::fs::read(name).map_err(|error| error.to_string())?;
    receiptmark::Logo::from_png(&bytes)
})?;
```

Control characters in the text are removed, so a customer's name can't open the cash drawer.

## Limits

- **Real printers:** the commands follow ESC/POS and are covered by tests, but have not been tried on a physical printer yet. If you try one, please [open an issue](https://github.com/sulaksana23/receiptmark/issues) with the model and the result.
- **Characters:** accented Latin letters print without the accent. Other characters outside ASCII, such as Chinese or Arabic, print as `?`. The SVG shows them as written.
- **Logos:** only PNG pictures work, and the terminal preview shows `[LOGO]` in their place.

## License

[MIT](LICENSE), © 2026 Bali Tech Solution.
