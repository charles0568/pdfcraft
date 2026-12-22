//! Pages draw small text fitted to the pixel grid (`Options::hint_text`, #730), whole and in tiles.
//! craft-pdf's `hint_text` tests cover the fitting itself for each font format.

use super::*;

/// "HHH" in Helvetica at 10 pt on a 60 × 40 pt page, its baseline half a pixel off the grid at
/// 96 dpi. Unfitted, the stems' first row is grey.
#[test]
fn small_text_ends_its_stems_on_whole_pixel_rows() {
    const SCALE: f32 = 96.0 / 72.0;
    let baseline = 40.0 - 25.5 / SCALE;
    let content = format!("BT /F1 10 Tf 5 {baseline} Td (HHH) Tj ET");
    let pdf = format!(
        "%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 60 40] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj
4 0 obj << /Length {} >> stream
{content}
endstream endobj
5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj
trailer << /Root 1 0 R >>
%%EOF",
        content.len()
    );
    let mut renderer = PageRenderer::new(Arc::new(pdf.into_bytes()), RenderConfig::default());
    for tile in [None, Some(Tile { x: 0, y: 0, w: 80, h: 40 })] {
        let page = renderer.render(RenderRequest { page: 0, kind: RequestKind::Pixels, tile, scale: SCALE, tag: 0, preview: false });
        assert!(page.error.is_none(), "{:?}", page.error);
        let ink = |x: u32, y: u32| 1.0 - f32::from(page.rgba[((y * page.width + x) * 4) as usize]) / 255.0;
        let column_ink = |x: u32| (0..page.height).map(|y| ink(x, y)).sum::<f32>();
        // The most inked column is the middle of a stem.
        let stem = (0..page.width).max_by(|a, b| column_ink(*a).total_cmp(&column_ink(*b))).expect("the page has columns");
        let rows: Vec<f32> = (0..page.height).map(|y| ink(stem, y)).filter(|&v| v > 0.05).collect();
        let (first, last) = (rows.first().expect("the text draws ink"), rows.last().expect("the text draws ink"));
        assert!(*first >= 0.9 && *last >= 0.9, "tile {tile:?}: the stem's first and last rows are {first:.2} and {last:.2} inked");
    }
}
