//! A tiny runner for the two networks. Weights are 16-bit floats made by tools/scan/export.py.
pub struct Map { pub c: usize, pub h: usize, pub w: usize, pub v: Vec<f32> }
impl Map { pub fn new(c: usize, h: usize, w: usize) -> Map { Map { c, h, w, v: vec![0.0; c * h * w] } } }
struct Conv { i: usize, o: usize, k: usize, s: usize, w: Vec<f32>, b: Vec<f32> }
fn half(x: u16) -> f32 { let (s, e, m) = ((x >> 15) as u32, (x >> 10 & 31) as u32, (x & 1023) as u32); let v = if e == 0 { m as f32 * 2f32.powi(-24) } else { f32::from_bits((e + 112) << 23 | m << 13) }; if s == 1 { -v } else { v } }
struct Reader<'a> { b: &'a [u8], at: usize }
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<Vec<f32>, String> { let e = self.at + n * 2; let s = self.b.get(self.at..e).ok_or("the scanner's data file is too short")?; self.at = e; Ok(s.chunks_exact(2).map(|x| half(u16::from_le_bytes([x[0], x[1]]))).collect()) }
    fn conv(&mut self, i: usize, o: usize, k: usize, s: usize) -> Result<Conv, String> { Ok(Conv { i, o, k, s, w: self.take(i * o * k * k)?, b: self.take(o)? }) }
}
impl Conv {
    fn run(&self, x: &Map, relu: bool) -> Map {
        debug_assert_eq!(x.c, self.i); let p = self.k / 2; let (h, w) = (x.h.div_ceil(self.s), x.w.div_ceil(self.s)); let mut out = Map::new(self.o, h, w); let pw = x.w + 2 * p;
        // rows with a zero border, so the inner loop needs no edge checks
        let pad: Vec<f32> = if p == 0 { vec![] } else { let mut v = vec![0.0; x.c * x.h * pw]; for r in 0..x.c * x.h { v[r * pw + p..r * pw + p + x.w].copy_from_slice(&x.v[r * x.w..(r + 1) * x.w]); } v }; let src = if p == 0 { &x.v } else { &pad };
        for o in 0..self.o { let plane = &mut out.v[o * h * w..(o + 1) * h * w]; plane.fill(self.b[o]);
            for i in 0..self.i { for ky in 0..self.k { let kw = &self.w[((o * self.i + i) * self.k + ky) * self.k..][..self.k];
                for y in 0..h { let sy = y * self.s + ky; if sy < p || sy - p >= x.h { continue; } let row = &src[(i * x.h + sy - p) * pw..][..pw]; let dst = &mut plane[y * w..(y + 1) * w];
                    match (self.k, self.s) {
                        (3, 1) => { let (a, b, c) = (kw[0], kw[1], kw[2]); let (r0, r1, r2) = (&row[..w], &row[1..w + 1], &row[2..w + 2]); for t in 0..w { dst[t] += a * r0[t] + b * r1[t] + c * r2[t]; } }
                        (3, _) => { for (t, d) in dst.iter_mut().enumerate() { let q = &row[t * self.s..t * self.s + 3]; *d += kw[0] * q[0] + kw[1] * q[1] + kw[2] * q[2]; } }
                        _ => { let a = kw[0]; for (d, r) in dst.iter_mut().zip(row) { *d += a * r; } }
                    } } } }
            if relu { for v in plane { *v = v.max(0.0); } } }
        out
    }
}
struct Dense { i: usize, w: Vec<f32>, b: Vec<f32> }
impl Dense { fn run(&self, x: &[f32]) -> Vec<f32> { self.b.iter().enumerate().map(|(o, b)| { let w = &self.w[o * self.i..(o + 1) * self.i]; let mut s = [0f32; 8]; for (a, c) in w.chunks_exact(8).zip(x.chunks_exact(8)) { for k in 0..8 { s[k] += a[k] * c[k]; } } let n = self.i / 8 * 8; b + s.iter().sum::<f32>() + w[n..].iter().zip(&x[n..]).map(|(a, c)| a * c).sum::<f32>() }).collect() } }
fn double(x: &Map) -> Map { let mut o = Map::new(x.c, x.h * 2, x.w * 2); for c in 0..x.c { for y in 0..o.h { for t in 0..o.w { o.v[(c * o.h + y) * o.w + t] = x.v[(c * x.h + y / 2) * x.w + t / 2]; } } } o }
fn add(mut a: Map, b: &Map) -> Map { for (x, y) in a.v.iter_mut().zip(&b.v) { *x += y; } a }
/// One slot picture (3 x 60 x 72) to 48 bee kinds, gifted, and 26 levels.
pub struct Slots { c: Vec<Conv>, a: Dense, o: Dense }
impl Slots {
    pub fn load(b: &[u8]) -> Result<Slots, String> { let b = b.strip_prefix(b"BSSSLOT1").ok_or("the slot network file is not the right kind")?; let mut r = Reader { b, at: 0 }; let c = [(3, 24, 3, 2), (24, 32, 3, 1), (32, 48, 3, 2), (48, 64, 3, 1), (64, 80, 3, 2), (80, 96, 3, 1), (96, 24, 1, 1)].iter().map(|&(i, o, k, s)| r.conv(i, o, k, s)).collect::<Result<_, _>>()?; let a = Dense { i: 1728, w: r.take(1728 * 160)?, b: r.take(160)? }; let o = Dense { i: 160, w: r.take(160 * 75)?, b: r.take(75)? }; if r.at != b.len() { return Err("the slot network file has the wrong size".into()); } Ok(Slots { c, a, o }) }
    pub fn run(&self, x: Map) -> Vec<f32> { let mut x = x; for c in &self.c { x = c.run(&x, true); } let h: Vec<f32> = self.a.run(&x.v).into_iter().map(|v| v.max(0.0)).collect(); self.o.run(&h) }
}
/// A picture (sides are multiples of 16) to a quarter-size map: chance of a slot center, one column step, one row step.
pub struct Grid { a: Vec<Conv>, b: Vec<Conv>, c: Vec<Conv>, u: Conv, v: Conv, w: Conv, x: Conv, o: Conv }
impl Grid {
    pub fn load(b: &[u8]) -> Result<Grid, String> { let b = b.strip_prefix(b"BSSGRID1").ok_or("the grid network file is not the right kind")?; let mut r = Reader { b, at: 0 }; let g = Grid { a: vec![r.conv(3, 16, 3, 2)?, r.conv(16, 24, 3, 2)?, r.conv(24, 24, 3, 1)?], b: vec![r.conv(24, 40, 3, 2)?, r.conv(40, 40, 3, 1)?], c: vec![r.conv(40, 64, 3, 2)?, r.conv(64, 64, 3, 1)?, r.conv(64, 64, 3, 1)?], u: r.conv(64, 40, 1, 1)?, v: r.conv(40, 40, 3, 1)?, w: r.conv(40, 24, 1, 1)?, x: r.conv(24, 24, 3, 1)?, o: r.conv(24, 5, 1, 1)? }; if r.at != b.len() { return Err("the grid network file has the wrong size".into()); } Ok(g) }
    pub fn run(&self, x: Map) -> Map { let f = |l: &[Conv], x: Map| l.iter().fold(x, |x, c| c.run(&x, true)); let a = f(&self.a, x); let b = { let mut m = self.b[0].run(&a, true); m = self.b[1].run(&m, true); m }; let c = { let m = self.c[0].run(&b, true); let m = self.c[1].run(&m, true); self.c[2].run(&m, true) }; let b = self.v.run(&add(double(&self.u.run(&c, true)), &b), true); self.o.run(&self.x.run(&add(double(&self.w.run(&b, true)), &a), true), false) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn half_floats_and_convolution_are_right() { assert_eq!(half(0x3c00), 1.0); assert_eq!(half(0xc000), -2.0); assert_eq!(half(0x3555), 0.33325195); assert_eq!(half(1), 2f32.powi(-24));
        let c = Conv { i: 1, o: 1, k: 3, s: 2, w: vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0], b: vec![0.5] }; let x = Map { c: 1, h: 3, w: 4, v: (0..12).map(|x| x as f32).collect() }; let o = c.run(&x, false); assert_eq!((o.h, o.w), (2, 2)); assert_eq!(o.v, vec![2.5, 8.5, 26.5, 32.5]); }
}
