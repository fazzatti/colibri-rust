use super::*;
use std::fmt::Write;
impl Color {
    fn css(self) -> String {
        format!("rgb({},{},{})", self.r, self.g, self.b)
    }
    fn rgba(self) -> [u8; 4] {
        [self.r, self.g, self.b, 255]
    }
}
#[derive(Debug, Copy, Clone)]
struct Cell {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

fn cells(matrix: &Matrix, settings: Settings) -> impl Iterator<Item = Cell> {
    let side = settings.size - 2 * settings.padding;
    let edges: [usize; 8] =
        std::array::from_fn(|i| (settings.padding + (i as u32 * side + 3) / 7) as usize);
    matrix.iter().enumerate().flat_map(move |(y, row)| {
        row.iter()
            .enumerate()
            .filter(|(_, filled)| **filled)
            .map(move |(x, _)| Cell {
                x: edges[x],
                y: edges[y],
                width: edges[x + 1] - edges[x],
                height: edges[y + 1] - edges[y],
            })
    })
}
pub(super) fn svg(matrix: &Matrix, settings: Settings) -> String {
    let size = settings.size;
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}" shape-rendering="crispEdges">"#
    );
    if let Some(bg) = settings.background {
        write!(
            out,
            r#"<rect width="{size}" height="{size}" fill="{}"/>"#,
            bg.css()
        )
        .expect("write to string")
    }
    write!(out, r#"<g fill="{}">"#, settings.foreground.css()).expect("write to string");
    for Cell {
        x,
        y,
        width,
        height,
    } in cells(matrix, settings)
    {
        write!(
            out,
            r#"<rect x="{x}" y="{y}" width="{width}" height="{height}"/>"#
        )
        .expect("write to string")
    }
    out.push_str("</g></svg>");
    out
}
pub(super) fn rgba(matrix: &Matrix, settings: Settings) -> Vec<u8> {
    let size = settings.size as usize;
    let backdrop = settings.background.map(Color::rgba).unwrap_or_default();
    let mut pixels = vec![backdrop; size * size];
    for cell in cells(matrix, settings) {
        for y in cell.y..cell.y + cell.height {
            let start = y * size + cell.x;
            pixels[start..start + cell.width].fill(settings.foreground.rgba())
        }
    }
    pixels.into_flattened()
}
