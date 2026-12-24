//! SVG print preview for TEPRA raster rows.

use crate::{font, tepra::TapeWidth};
use anyhow::Result;

pub use label_renderer::preview::PreviewResult;

/// Show the label bitmap and ask for confirmation.
pub fn show_preview(
    rows: &[Vec<u8>],
    tape: TapeWidth,
    label_text: &str,
    top_margin_bits: usize,
    bottom_margin_bits: usize,
    left_margin_rows: u32,
    right_margin_rows: u32,
) -> Result<PreviewResult> {
    label_renderer::preview::show_preview(
        rows,
        font::geometry(tape, top_margin_bits, bottom_margin_bits),
        label_text,
        left_margin_rows,
        right_margin_rows,
    )
}
