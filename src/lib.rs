//! Write receipts in plain text, then preview them as SVG or print them on a
//! thermal printer that understands ESC/POS.
//!
//! ```
//! let receipt = receiptmark::parse("# SUNSET COFFEE\n---\n2 x Latte | 7.00").unwrap();
//! let paper = receiptmark::Paper::default();
//!
//! println!("{}", receiptmark::text(&receipt, paper));
//! let svg = receiptmark::svg(&receipt, paper);
//! let bytes = receiptmark::escpos(&receipt, paper);
//! # assert!(svg.starts_with("<svg") && bytes.starts_with(b"\x1b@"));
//! ```

mod escpos;
mod layout;
mod logo;
mod markup;
mod svg;

pub use escpos::escpos;
pub use layout::{Paper, text};
pub use logo::Logo;
pub use markup::{Align, Block, ParseError, Receipt, parse, parse_with};
pub use svg::svg;
