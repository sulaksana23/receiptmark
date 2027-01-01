//! The smallest bridge the playground needs: bytes in, bytes out, no generated glue.

use receiptmark::{Logo, Paper};

/// Space for the page to write its input into.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `ptr` and `len` must come from `alloc` or `render`, and be freed only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// Renders the receipt as SVG (0), text (1) or ESC/POS (2).
///
/// The result is `ptr << 32 | len`; its first byte is 0 for success, 1 for an error message.
///
/// # Safety
/// Both slices must be readable memory of the given length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn render(
    source: *const u8,
    source_len: usize,
    logo: *const u8,
    logo_len: usize,
    columns: usize,
    format: u32,
) -> u64 {
    let source = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(source, source_len) });
    let logo = unsafe { std::slice::from_raw_parts(logo, logo_len) };
    let paper = Paper::with_columns(columns).unwrap_or_default();

    // A browser has no files, so every [logo] line shows the picture chosen on the page.
    let parsed = receiptmark::parse_with(&source, |_| {
        if logo.is_empty() {
            Err("choose a PNG with the Logo button to show it here".into())
        } else {
            Logo::from_png(logo)
        }
    });

    let (status, body) = match parsed {
        Ok(receipt) => (
            0,
            match format {
                0 => receiptmark::svg(&receipt, paper).into_bytes(),
                1 => receiptmark::text(&receipt, paper).into_bytes(),
                _ => receiptmark::escpos(&receipt, paper),
            },
        ),
        Err(error) => (1, error.to_string().into_bytes()),
    };

    let mut output = Vec::with_capacity(body.len() + 1);
    output.push(status);
    output.extend(body);
    let output = output.into_boxed_slice();
    let len = output.len() as u64;
    (Box::into_raw(output).cast::<u8>() as u64) << 32 | len
}
