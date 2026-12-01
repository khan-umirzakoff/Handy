//! The Shivir mark, traced from the owner's logo (src-tauri/icons/brand/shivir-mark.svg).

use gpui_kit::{Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

const W: f32 = 284.5;
const H: f32 = 226.1;
/// Absolute M, L, C and Z commands, each followed by its numbers, separated by spaces.
const D: &str = "M185.3 0.1C164.1 1.1 144.2 9.8 126.7 25.8C124.4 27.9 122.8 29.6 120.7 32C119.9 33 118.6 34.4 118 35.1C116.2 37 114.5 39 113.1 40.9C112.4 41.8 111.3 43.1 110.7 43.9C107.5 47.8 101.6 55.8 97.8 61.4C95.6 64.6 94.7 65.8 92.8 68.2C89.3 72.8 87.2 75.4 85.8 76.9C85.1 77.7 83.5 79.5 82.4 80.7C77.4 86.2 71.4 91.6 64.7 96.6C61.2 99.2 55.9 102 48 105.5C36.6 110.6 23.4 112.3 11 110.3C8.8 109.9 6.2 109.5 5.3 109.2C1.5 108.2 -1.1 110.5 0.6 113.2C2.7 116.7 12.3 124.9 18.7 128.7C29.9 135.4 37.3 138.1 50.4 140.5C59.8 142.1 75.4 141.2 85.5 138.3C92.4 136.4 102.8 132 109 128.4C114.2 125.4 119.4 122.1 122.7 119.6C123.9 118.8 125.4 117.7 126.1 117.2C127.6 116.2 128.5 115.5 131.2 113.2C132.2 112.4 133.8 111.1 134.7 110.4C135.6 109.6 137.1 108.4 138.1 107.5C141.1 105 145.8 101.3 149.4 98.5C150.7 97.5 152.4 96.1 153 95.5C155.3 93.5 157.9 91.5 163.8 87C182.9 72.6 197.4 66 216 63.2C224.3 61.9 236.1 62.1 245.1 63.5C246.1 63.7 247.8 64 248.8 64.1C251.3 64.5 254.5 65.2 256.5 65.8C262.5 67.7 268.2 69.8 275.7 73C280.1 74.7 281.8 74.8 283.3 73.1C285.1 71.1 284.8 68.6 282 62.5C270.3 37.8 251 19 225.8 7.7C219.1 4.7 209.4 2.1 198.9 0.7C195.8 0.2 188.5 -0.1 185.3 0.1ZM209.2 108.9C200.2 109.4 187.4 112.3 179.9 115.5C173.7 118.1 167 121.4 162.9 124C161.6 124.8 159.5 126.2 158.2 127C154 129.5 152 130.9 147.2 134.4C145.8 135.5 143.6 137.1 142.2 138.1C140.9 139.1 138.7 140.7 137.4 141.7C132.1 145.8 128.3 148.5 121.2 153.1C113.6 158.1 106.6 161.7 95.8 166.3C90.5 168.5 81.2 170.9 72.8 172.1C59.8 174.1 45.2 173.4 31.2 170.1C29.8 169.8 27.6 169.2 26.4 169C22.8 168.1 21.8 167.9 18.5 166.8C10.8 164.3 9.9 164.2 8.2 165.8C6.1 167.8 6.7 170.3 10.7 175.7C20.7 189.4 25.8 194.8 38.5 204.7C52.3 215.6 70.5 223.4 86.5 225.2C96.9 226.4 105.8 226.3 113.1 225C119.1 223.8 125.2 222 129.8 220C138.8 216.1 141.4 214.7 148.7 209.6C150.6 208.3 153.3 206.3 154.7 205.2C156.1 204.1 157.9 202.7 158.7 202.1C162.3 199.3 164.7 197.1 169.3 192.9C174.4 188.1 175.3 187.3 180.7 181.8C190.8 171.6 196.1 166.4 197.3 165.3C198 164.7 199.4 163.3 200.5 162.3C213.5 150.2 229 142.3 242.2 140.9C243.1 140.8 244.7 140.6 245.5 140.5C247.7 140.2 252.8 140.2 255 140.3C264.1 141.1 270.1 142.5 276.4 145.3C281.4 147.5 283.2 147.6 284.2 145.5C285.9 142.1 275.8 130.7 264.2 123C248.3 112.4 229.4 107.6 209.2 108.9Z";

/// D's commands, each with its numbers.
fn commands() -> impl Iterator<Item = (&'static str, Vec<f32>)> {
    let starts: Vec<usize> = D
        .match_indices(|c: char| c.is_ascii_alphabetic())
        .map(|(i, _)| i)
        .collect();
    (0..starts.len()).map(move |k| {
        let (i, end) = (starts[k], starts.get(k + 1).copied().unwrap_or(D.len()));
        let v = D[i + 1..end]
            .split_whitespace()
            .filter_map(|n| n.parse().ok())
            .collect();
        (&D[i..=i], v)
    })
}

/// Paints the mark `width` wide, centred in `b`.
pub fn paint(b: Bounds<Pixels>, window: &mut Window, width: f32, color: Hsla) {
    let s = width / W;
    let o = b.origin
        + point(
            (b.size.width - px(width)) / 2.0,
            (b.size.height - px(H * s)) / 2.0,
        );
    let pt = |x: f32, y: f32| o + point(px(x * s), px(y * s));
    let mut p = PathBuilder::fill();
    for (c, v) in commands() {
        match (c, v.as_slice()) {
            ("M", &[x, y]) => p.move_to(pt(x, y)),
            ("L", &[x, y]) => p.line_to(pt(x, y)),
            ("C", &[x1, y1, x2, y2, x, y]) => p.cubic_bezier_to(pt(x, y), pt(x1, y1), pt(x2, y2)),
            ("Z", []) => p.close(),
            _ => debug_assert!(false, "unexpected mark command {c} {v:?}"),
        }
    }
    if let Ok(path) = p.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_outline_is_two_closed_shapes_of_known_commands() {
        let cmds: Vec<_> = super::commands().collect();
        assert!(
            cmds.iter()
                .all(|(c, v)| matches!((*c, v.len()), ("M", 2) | ("L", 2) | ("C", 6) | ("Z", 0)))
        );
        assert_eq!(cmds.iter().filter(|(c, _)| *c == "M").count(), 2);
        assert_eq!(cmds.iter().filter(|(c, _)| *c == "Z").count(), 2);
    }
}
