//! xoshiro256++ seeded with splitmix64. Written out here so results never change with a library update.
#[derive(Clone, Debug)]
pub struct Rng { s: [u64; 4] }
fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
impl Rng {
    pub fn new(seed: u64) -> Self { let mut x = seed; Rng { s: [splitmix(&mut x), splitmix(&mut x), splitmix(&mut x), splitmix(&mut x)] } }
    /// Independent stream for a (seed, stream) pair.
    pub fn stream(seed: u64, stream: u64) -> Self { let mut x = seed ^ stream.wrapping_mul(0xA0761D6478BD642F); let a = splitmix(&mut x); Rng::new(a ^ stream) }
    #[inline] pub fn next(&mut self) -> u64 {
        let s = &mut self.s;
        let r = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0]; s[3] ^= s[1]; s[1] ^= s[2]; s[0] ^= s[3]; s[2] ^= t; s[3] = s[3].rotate_left(45);
        r
    }
    #[inline] pub fn f(&mut self) -> f64 { (self.next() >> 11) as f64 * (1.0 / (1u64 << 53) as f64) }
    #[inline] pub fn below(&mut self, n: usize) -> usize { ((self.next() >> 32).wrapping_mul(n as u64) >> 32) as usize }
    #[inline] pub fn chance(&mut self, p: f64) -> bool { p >= 1.0 || (p > 0.0 && self.f() < p) }
    #[inline] pub fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    /// Uniform point in a disc.
    #[inline] pub fn disc(&mut self, r: f64) -> (f64, f64) { let a = self.f() * std::f64::consts::TAU; let d = r * self.f().sqrt(); (a.cos() * d, a.sin() * d) }
    pub fn normal(&mut self) -> f64 { let u = self.f().max(1e-300); (-2.0 * u.ln()).sqrt() * (self.f() * std::f64::consts::TAU).cos() }
    pub fn shuffle<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); } }
}
