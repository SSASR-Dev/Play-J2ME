//! MIDP Image and Graphics drawing into 32-bit ARGB pixel buffers.

use super::*;

pub struct ImageData {
    w: i32,
    h: i32,
    p: UnsafeCell<Vec<i32>>,
}
pub type Image = Ref<ImageData>;

impl ImageData {
    #[allow(clippy::mut_from_ref)]
    #[inline(always)]
    pub fn px(&self) -> &mut [i32] {
        // One drawing call at a time touches the buffer; `region` copies when source and target are the same image.
        unsafe { &mut *self.p.get() }
    }
}

const OPAQUE: i32 = 0xFF000000u32 as i32;

impl Image {
    pub fn make(w: i32, h: i32, p: Vec<i32>) -> Image {
        Ref::from(ImageData { w, h, p: UnsafeCell::new(p) })
    }
    pub fn get_width(&self) -> i32 {
        self.w
    }
    pub fn get_height(&self) -> i32 {
        self.h
    }
    #[allow(clippy::too_many_arguments)]
    pub fn get_rgb(&self, out: Arr<i32>, at: i32, stride: i32, x: i32, y: i32, w: i32, h: i32) {
        for j in 0..h {
            for i in 0..w {
                out.put(at + j * stride + i, self.px()[((y + j) * self.w + x + i) as usize]);
            }
        }
    }
    pub fn get_graphics(&self) -> Graphics {
        Graphics::on(self)
    }
}

pub fn image_create_image_2(w: i32, h: i32) -> Image {
    Image::make(w, h, vec![-1; (w * h) as usize])
}
pub fn image_create_image_3(b: Arr<i8>, from: i32, n: i32) -> Image {
    let v: Vec<u8> = b.to_vec()[from as usize..(from + n) as usize].iter().map(|&x| x as u8).collect();
    decode_png(&v)
}
pub fn image_create_rgb_image_4(a: Arr<i32>, w: i32, h: i32, alpha: bool) -> Image {
    if a.len() < w * h {
        panic!("ArrayIndexOutOfBoundsException");
    }
    Image::make(w, h, (0..w * h).map(|i| if alpha { a.at(i) } else { a.at(i) | OPAQUE }).collect())
}

pub fn decode_png(b: &[u8]) -> Image {
    let be = |o: usize| u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
    let (mut w, mut h, mut bits, mut kind) = (0, 0, 0usize, 0);
    let (mut pal, mut trns, mut z): (&[u8], &[u8], Vec<u8>) = (&[], &[], Vec::new());
    let mut q = 8;
    while q + 8 <= b.len() {
        let (n, d) = (be(q), q + 8);
        match &b[q + 4..d] {
            b"IHDR" => (w, h, bits, kind) = (be(d), be(d + 4), b[d + 8] as usize, b[d + 9]),
            b"PLTE" => pal = &b[d..d + n],
            b"tRNS" => trns = &b[d..d + n],
            b"IDAT" => z.extend_from_slice(&b[d..d + n]),
            b"IEND" => break,
            _ => {}
        }
        q = d + n + 4;
    }
    let channels = match kind {
        2 => 3,
        6 => 4,
        4 => 2,
        _ => 1,
    };
    let (bpp, stride) = ((channels * bits / 8).max(1), (w * channels * bits).div_ceil(8));
    // The game builds PNGs whose checksum is not always valid, so only the deflate data is read.
    let raw = match miniz_oxide::inflate::decompress_to_vec(z.get(2..).unwrap_or(&[])) {
        Ok(v) => v,
        Err(e) => e.output,
    };
    let mut raw = raw;
    raw.resize((stride + 1) * h, 0);
    let mut out = Vec::with_capacity(w * h);
    let mut prev = vec![0u8; stride];
    for row in raw.chunks_exact(stride + 1) {
        let mut cur = row[1..].to_vec();
        for x in 0..stride {
            let a = if x >= bpp { cur[x - bpp] as i32 } else { 0 };
            let ul = if x >= bpp { prev[x - bpp] as i32 } else { 0 };
            let u = prev[x] as i32;
            let add = match row[0] {
                1 => a,
                2 => u,
                3 => (a + u) / 2,
                4 => {
                    let (pa, pb, pc) = ((u - ul).abs(), (a - ul).abs(), (a + u - 2 * ul).abs());
                    if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        u
                    } else {
                        ul
                    }
                }
                _ => 0,
            };
            cur[x] = cur[x].wrapping_add(add as u8);
        }
        for x in 0..w {
            let argb = |a: u8, r: u8, g: u8, b: u8| i32::from_be_bytes([a, r, g, b]);
            out.push(match kind {
                0 | 3 => {
                    let k = if bits == 8 {
                        cur[x] as usize
                    } else {
                        (cur[x * bits / 8] as usize >> (8 - bits - (x * bits) % 8)) & ((1 << bits) - 1)
                    };
                    if kind == 3 {
                        argb(trns.get(k).copied().unwrap_or(255), pal[k * 3], pal[k * 3 + 1], pal[k * 3 + 2])
                    } else {
                        let g = (k * 255 / ((1 << bits) - 1)) as u8;
                        argb(255, g, g, g)
                    }
                }
                2 => argb(255, cur[x * 3], cur[x * 3 + 1], cur[x * 3 + 2]),
                6 => argb(cur[x * 4 + 3], cur[x * 4], cur[x * 4 + 1], cur[x * 4 + 2]),
                _ => argb(cur[x * 2 + 1], cur[x * 2], cur[x * 2], cur[x * 2]),
            });
        }
        prev = cur;
    }
    Image::make(w as i32, h as i32, out)
}

#[derive(Default)]
pub struct FontData;
pub type Font = Ref<FontData>;
impl Font {
    pub fn get_height(&self) -> i32 {
        12
    }
}
pub fn font_get_default_font_0() -> Font {
    Ref::from(FontData)
}

pub struct Canvas2d {
    d: Image,
    tx: J<i32>,
    ty: J<i32>,
    c: J<i32>,
    /// Clip rectangle in device pixels: left, top, right, bottom.
    clip: J<[i32; 4]>,
    /// Part of the picture used as if it were the whole screen: left, top, width, height. See `set_stage`.
    stage: J<[i32; 4]>,
}
pub type Graphics = Ref<Canvas2d>;

#[inline(always)]
fn blend(s: i32, d: i32) -> i32 {
    let a = (s as u32 >> 24) as i32;
    let n = 255 - a;
    // x * 0x8081 >> 23 is x / 255 for every x up to 255 * 255.
    let mix = |sh: i32| (((s >> sh) & 255) as u32 * a as u32 + ((d >> sh) & 255) as u32 * n as u32) * 0x8081 >> 23;
    let m = (0xFF000000 | mix(16) << 16 | mix(8) << 8 | mix(0)) as i32;
    if a == 0 {
        d
    } else {
        m
    }
}

fn anchored(x: i32, y: i32, w: i32, h: i32, a: i32) -> (i32, i32) {
    let x = x - if a & 1 != 0 { w / 2 } else { 0 } - if a & 8 != 0 { w } else { 0 };
    let y = y - if a & 2 != 0 { h / 2 } else { 0 } - if a & 32 != 0 { h } else { 0 };
    (x, y)
}

impl Graphics {
    pub fn on(d: &Image) -> Graphics {
        Ref::from(Canvas2d {
            d: d.clone(),
            tx: J::new(0),
            ty: J::new(0),
            c: J::new(OPAQUE),
            clip: J::new([0, 0, d.w, d.h]),
            stage: J::new([0; 4]),
        })
    }
    /// Lets screens made for a fixed size draw in the middle of a larger picture. Clips and filled rectangles that span the
    /// stage reach to the edges of the picture instead. A width of 0 turns this off.
    pub fn set_stage(&self, x: i32, y: i32, w: i32, h: i32) {
        self.stage.set([x, y, w, h]);
    }
    fn origin(&self) -> (i32, i32) {
        let s = self.stage.get();
        (self.tx.get() + s[0], self.ty.get() + s[1])
    }
    /// A rectangle in device pixels: left, top, right, bottom.
    fn device(&self, x: i32, y: i32, w: i32, h: i32) -> [i32; 4] {
        let ((ox, oy), s) = (self.origin(), self.stage.get());
        let (a, b) = if s[2] > 0 && x <= 0 && x + w >= s[2] { (0, self.d.w) } else { (x + ox, x + ox + w) };
        let (c, d) = if s[2] > 0 && y <= 0 && y + h >= s[3] { (0, self.d.h) } else { (y + oy, y + oy + h) };
        [a, c, b, d]
    }
    /// Continues the picture in the given rectangle to the edges of the screen by repeating its outermost pixels: that many
    /// columns to the left and right, then that many rows below. 0 leaves a side alone.
    #[allow(clippy::too_many_arguments)]
    pub fn extend(&self, x: i32, y: i32, w: i32, h: i32, left: i32, right: i32, below: i32) {
        let ((ox, oy), c, px, s) = (self.origin(), self.clip.get(), self.d.px(), self.d.w);
        let (x, y) = (x + ox, y + oy);
        for j in y.max(c[1])..(y + h).min(c[3]) {
            if left > 0 {
                for i in (c[0]..x).rev() {
                    px[(j * s + i) as usize] = px[(j * s + i + left) as usize];
                }
            }
            if right > 0 {
                for i in x + w..c[2] {
                    px[(j * s + i) as usize] = px[(j * s + i - right) as usize];
                }
            }
        }
        if below > 0 {
            for j in (y + h).max(c[1])..c[3] {
                px.copy_within(((j - below) * s + c[0]) as usize..((j - below) * s + c[2]) as usize, (j * s + c[0]) as usize);
            }
        }
    }
    /// Fills the picture around the stage with a large, dark and blurred copy of what the stage shows.
    pub fn backdrop(&self) {
        let ([x, y, w, h], px, dw, dh) = (self.stage.get(), self.d.px(), self.d.w, self.d.h);
        if w == dw && h == dh {
            return;
        }
        // Averages over blocks of the stage, then a smooth enlargement of them that covers the whole picture.
        const B: i32 = 40;
        let (bw, bh) = (w / B, h / B);
        let mut small = vec![[0i32; 3]; (bw * bh) as usize];
        for j in 0..bh * B {
            for i in 0..bw * B {
                let p = px[((y + j) * dw + x + i) as usize];
                let t = &mut small[(j / B * bw + i / B) as usize];
                for k in 0..3 {
                    t[k] += p >> (16 - 8 * k) & 255;
                }
            }
        }
        let scale = (dw as f32 / w as f32).max(dh as f32 / h as f32) * B as f32;
        let at = |i: i32, d: i32, n: i32| {
            let v =
                (((i as f32 + 0.5 - d as f32 / 2.0) / scale + n as f32 / 2.0 - 0.5).clamp(0.0, (n - 1) as f32) * 256.0) as i32;
            (v >> 8, (v >> 8).min(n - 2) + 1, v & 255)
        };
        for j in 0..dh {
            let (r0, r1, fy) = at(j, dh, bh);
            for i in 0..dw {
                if j >= y && j < y + h && i >= x && i < x + w {
                    continue;
                }
                let (c0, c1, fx) = at(i, dw, bw);
                let mut p = OPAQUE;
                for k in 0..3 {
                    let g = |r: i32, c: i32| small[(r * bw + c) as usize][k] / (B * B);
                    let v =
                        (g(r0, c0) * (256 - fx) + g(r0, c1) * fx) * (256 - fy) + (g(r1, c0) * (256 - fx) + g(r1, c1) * fx) * fy;
                    p |= (v * 5 / 8 >> 16) << (16 - 8 * k);
                }
                px[(j * dw + i) as usize] = p;
            }
        }
    }

    pub fn translate(&self, x: i32, y: i32) {
        self.tx.set(self.tx.get() + x);
        self.ty.set(self.ty.get() + y);
    }
    pub fn set_clip(&self, x: i32, y: i32, w: i32, h: i32) {
        let r = self.device(x, y, w, h);
        self.clip.set([r[0].max(0), r[1].max(0), r[2].min(self.d.w), r[3].min(self.d.h)]);
    }
    pub fn clip_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        let (r, c) = (self.device(x, y, w, h), self.clip.get());
        self.clip.set([c[0].max(r[0]), c[1].max(r[1]), c[2].min(r[2]), c[3].min(r[3])]);
    }
    pub fn get_clip_x(&self) -> i32 {
        self.clip.get()[0] - self.origin().0
    }
    pub fn get_clip_y(&self) -> i32 {
        self.clip.get()[1] - self.origin().1
    }
    pub fn get_clip_width(&self) -> i32 {
        let c = self.clip.get();
        (c[2] - c[0]).max(0)
    }
    pub fn get_clip_height(&self) -> i32 {
        let c = self.clip.get();
        (c[3] - c[1]).max(0)
    }
    pub fn set_color(&self, v: i32) {
        self.c.set(v | OPAQUE);
    }
    pub fn get_display_color(&self, v: i32) -> i32 {
        v & 0xFFFFFF
    }
    pub fn set_font(&self, _: Font) {}
    pub fn get_font(&self) -> Font {
        font_get_default_font_0()
    }
    pub fn draw_string(&self, _: JStr, _: i32, _: i32, _: i32) {}

    fn span(&self, x1: i32, x2: i32, y: i32) {
        let c = self.clip.get();
        let (a, b) = (x1.max(c[0]), x2.min(c[2]));
        if y >= c[1] && y < c[3] && a < b {
            let o = y * self.d.w;
            self.d.px()[(o + a) as usize..(o + b) as usize].fill(self.c.get());
        }
    }
    pub fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        let (r, c) = (self.device(x, y, w, h), self.clip.get());
        for j in r[1].max(c[1])..r[3].min(c[3]) {
            self.span(r[0], r[2], j);
        }
    }
    pub fn draw_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        self.draw_line(x, y, x + w, y);
        self.draw_line(x, y + h, x + w, y + h);
        self.draw_line(x, y, x, y + h);
        self.draw_line(x + w, y, x + w, y + h);
    }
    pub fn draw_line(&self, x: i32, y: i32, x2: i32, y2: i32) {
        let ((tx, ty), c) = (self.origin(), self.clip.get());
        let (mut x, mut y, x2, y2) = (x + tx, y + ty, x2 + tx, y2 + ty);
        let (dx, dy) = ((x2 - x).abs(), -(y2 - y).abs());
        let (sx, sy) = (if x < x2 { 1 } else { -1 }, if y < y2 { 1 } else { -1 });
        let (mut e, color, px) = (dx + dy, self.c.get(), self.d.px());
        for _ in 0..20000 {
            if x >= c[0] && x < c[2] && y >= c[1] && y < c[3] {
                px[(y * self.d.w + x) as usize] = color;
            }
            if x == x2 && y == y2 {
                return;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    pub fn fill_triangle(&self, x1: i32, y1: i32, x2: i32, y2: i32, x3: i32, y3: i32) {
        let ((tx, ty), c) = (self.origin(), self.clip.get());
        let mut v = [(x1 + tx, y1 + ty), (x2 + tx, y2 + ty), (x3 + tx, y3 + ty)];
        if v[0].1 > v[1].1 {
            v.swap(0, 1)
        }
        if v[1].1 > v[2].1 {
            v.swap(1, 2)
        }
        if v[0].1 > v[1].1 {
            v.swap(0, 1)
        }
        let [(x1, y1), (x2, y2), (x3, y3)] = v;
        if y1 == y3 {
            self.span(x1.min(x2).min(x3), x1.max(x2).max(x3) + 1, y1);
            return;
        }
        let lerp = |a: i32, b: i32, n: i32, d: i32| a + ((b - a) as i64 * n as i64 / d as i64) as i32;
        for y in y1.max(c[1])..(y3 + 1).min(c[3]) {
            let a = lerp(x1, x3, y - y1, y3 - y1);
            let b = if y < y2 {
                lerp(x1, x2, y - y1, y2 - y1)
            } else if y3 == y2 {
                x2
            } else {
                lerp(x2, x3, y - y2, y3 - y2)
            };
            self.span(a.min(b), a.max(b) + 1, y);
        }
    }
    pub fn draw_arc(&self, _x: i32, _y: i32, _w: i32, _h: i32, _a: i32, _b: i32) {}
    pub fn fill_arc(&self, x: i32, y: i32, w: i32, h: i32, _a: i32, _b: i32) {
        self.fill_rect(x, y, w, h);
    }

    pub fn draw_image(&self, i: Image, x: i32, y: i32, a: i32) {
        let (x, y) = anchored(x, y, i.w, i.h, a);
        let (ox, oy) = self.origin();
        self.region(&i, 0, 0, i.w, i.h, 0, x + ox, y + oy);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_region(&self, i: Image, sx: i32, sy: i32, w: i32, h: i32, t: i32, x: i32, y: i32, a: i32) {
        let (dw, dh) = if t >= 4 { (h, w) } else { (w, h) };
        let (x, y) = anchored(x, y, dw, dh, a);
        let (ox, oy) = self.origin();
        self.region(&i, sx, sy, w, h, t, x + ox, y + oy);
    }
    #[allow(clippy::too_many_arguments)]
    fn region(&self, i: &Image, sx: i32, sy: i32, w: i32, h: i32, t: i32, x: i32, y: i32) {
        let (dw, dh) = if t >= 4 { (h, w) } else { (w, h) };
        let c = self.clip.get();
        let copy;
        let src: &[i32] = if i.same(&self.d) {
            copy = i.px().to_vec();
            &copy
        } else {
            i.px()
        };
        let dst = self.d.px();
        // Source position = origin + u * (ux, uy) + v * (vx, vy) for each MIDP transform.
        let (ox, oy, ux, uy, vx, vy) = match t {
            2 => (w - 1, 0, -1, 0, 0, 1),
            1 => (0, h - 1, 1, 0, 0, -1),
            3 => (w - 1, h - 1, -1, 0, 0, -1),
            5 => (0, h - 1, 0, -1, 1, 0),
            6 => (w - 1, 0, 0, 1, -1, 0),
            4 => (0, 0, 0, 1, 1, 0),
            7 => (w - 1, h - 1, 0, -1, -1, 0),
            _ => (0, 0, 1, 0, 0, 1),
        };
        let (u0, u1) = ((c[0] - x).max(0), (c[2] - x).min(dw));
        let step = uy * i.w + ux;
        for v in (c[1] - y).max(0)..(c[3] - y).min(dh) {
            let mut s = (sy + oy + u0 * uy + v * vy) * i.w + sx + ox + u0 * ux + v * vx;
            let mut q = ((y + v) * self.d.w + x + u0) as usize;
            if step == 1 && u1 > u0 {
                let n = (u1 - u0) as usize;
                for (d, &s) in dst[q..q + n].iter_mut().zip(&src[s as usize..s as usize + n]) {
                    *d = blend(s, *d);
                }
                continue;
            }
            for _ in u0..u1 {
                dst[q] = blend(src[s as usize], dst[q]);
                s += step;
                q += 1;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rgb(&self, r: Arr<i32>, from: i32, stride: i32, x: i32, y: i32, w: i32, h: i32, alpha: bool) {
        let ((ox, oy), c, dst) = (self.origin(), self.clip.get(), self.d.px());
        let (x, y) = (x + ox, y + oy);
        for v in (c[1] - y).max(0)..(c[3] - y).min(h) {
            for u in (c[0] - x).max(0)..(c[2] - x).min(w) {
                let (s, q) = (r.at(from + v * stride + u), ((y + v) * self.d.w + x + u) as usize);
                dst[q] = if alpha { blend(s, dst[q]) } else { s | OPAQUE };
            }
        }
    }
}
