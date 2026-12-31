# receiptmark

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

Lines are 32 characters wide, which suits 58 mm paper. For 80 mm paper, add `--width 48`. Use `-` as the file to read from another program.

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
| `[feed] 3` | Blank lines, from 1 to 20 |
| `[cut]` | Cut the paper |
| `[drawer]` | Open the cash drawer |
| `// note` | Comment, not printed |
| `\[cut]` | Print the rest of the line as it is |

If a command is wrong, the error names the line.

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

Control characters in the text are removed, so a customer's name can't open the cash drawer.

## Limits

- **Real printers:** the commands follow ESC/POS and are covered by tests, but have not been tried on a physical printer yet. If you try one, please [open an issue](https://github.com/sulaksana23/receiptmark/issues) with the model and the result.
- **Characters:** accented Latin letters print without the accent. Other characters outside ASCII, such as Chinese or Arabic, print as `?`. The SVG shows them as written.
- **Images:** logos are not supported yet.

## License

[MIT](LICENSE), © 2026 Bali Tech Solution.
