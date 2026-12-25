//! Enlarges the picture for windows that take pixels.

/// Where the pixels along one side come from: the first of two neighbours, and how much of the second out of 256.
fn weights(from: usize, to: usize, smooth: bool) -> Vec<(usize, u32)> {
    let step = from as f32 / to as f32;
    // Sharp pixels only mix where one of the screen lies across the border between two of the game.
    let soft = if smooth { 1.0 } else { step.min(1.0) };
    (0..to)
        .map(|i| {
            let at = ((i as f32 + 0.5) * step - 0.5).max(0.0);
            let first = (at as usize).min(from - 1);
            let part = ((at - first as f32 - 0.5) / soft + 0.5).clamp(0.0, 1.0);
            if first + 1 < from {
                (first, (part * 256.0).round() as u32)
            } else {
                (first, 0)
            }
        })
        .collect()
}

/// `a` and `b` mixed: `part` of 256 is `b`.
#[inline(always)]
fn mix(a: u32, b: u32, part: u32) -> u32 {
    let (even, odd) = (0x00FF00FF, 0xFF00FF00);
    let e = ((a & even) * (256 - part) + (b & even) * part) >> 8 & even;
    let o = ((a >> 8 & even) * (256 - part) + (b >> 8 & even) * part) & odd;
    e | o
}

#[derive(Default)]
pub struct Scaler {
    key: (usize, usize, usize, usize, bool),
    columns: Vec<(usize, u32)>,
    rows: Vec<(usize, u32)>,
    /// The picture with its final width.
    wide: Vec<u32>,
}

impl Scaler {
    /// Draws `from` (`w` x `h`) into the rectangle `dw` x `dh` at the start of `to`, whose rows are `stride` pixels apart.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        from: &[u32],
        (w, h): (usize, usize),
        to: &mut [u32],
        stride: usize,
        (dw, dh): (usize, usize),
        smooth: bool,
    ) {
        if from.len() < w * h || w * h == 0 || dw * dh == 0 || to.len() < stride * (dh - 1) + dw {
            return;
        }
        if self.key != (w, h, dw, dh, smooth) {
            self.key = (w, h, dw, dh, smooth);
            self.columns = weights(w, dw, smooth);
            self.rows = weights(h, dh, smooth);
        }
        self.wide.resize(dw * h, 0);
        for (row, out) in from.chunks_exact(w).zip(self.wide.chunks_exact_mut(dw)) {
            for (o, &(x, part)) in out.iter_mut().zip(&self.columns) {
                *o = if part == 0 { row[x] } else { mix(row[x], row[x + 1], part) };
            }
        }
        for (y, &(from, part)) in self.rows.iter().enumerate() {
            let out = &mut to[y * stride..y * stride + dw];
            let a = &self.wide[from * dw..(from + 1) * dw];
            if part == 0 {
                out.copy_from_slice(a);
            } else {
                let b = &self.wide[(from + 1) * dw..(from + 2) * dw];
                for ((o, &a), &b) in out.iter_mut().zip(a).zip(b) {
                    *o = mix(a, b, part);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_pixels() {
        let from: Vec<u32> = (0..12).map(|v| 0xFF000000 | v * 0x111111).collect();
        for smooth in [false, true] {
            let mut same = vec![0; 12];
            Scaler::default().draw(&from, (4, 3), &mut same, 4, (4, 3), smooth);
            assert_eq!(same, from);
        }
        let mut large = vec![0; 14 * 9];
        Scaler::default().draw(&from, (4, 3), &mut large, 14, (12, 9), false);
        for y in 0..9 {
            for x in 0..12 {
                assert_eq!(large[y * 14 + x], from[y / 3 * 4 + x / 3], "{x} {y}");
            }
        }
    }
}
