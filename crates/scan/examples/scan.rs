//! Try the scanner on PPM pictures: cargo run --release -p bss-scan --example scan -- a.ppm b.ppm. Prints one JSON line per picture.
fn main() {
    let d = std::path::PathBuf::from(std::env::var("SCAN_DATA").unwrap_or_else(|_| "data".into())); let r = |n: &str| std::fs::read(d.join(n)).unwrap_or_else(|e| panic!("{n}: {e}")); let bees: Vec<String> = serde_json::from_slice(&r("scan/bees.json")).unwrap(); let s = bss_scan::Scanner::load(&r("scan/slots.bin"), &r("scan/grid.bin"), bees).unwrap();
    for f in std::env::args().skip(1) {
        let (f, c) = match f.split_once('@') { Some((f, c)) => { let v: Vec<f64> = c.split(',').map(|x| x.parse().unwrap()).collect(); (f.to_string(), Some(([[v[0], v[1]], [v[2], v[3]], [v[4], v[5]], [v[6], v[7]]], 0))) } None => (f, None) }; let b = std::fs::read(&f).unwrap(); let mut i = 0; let mut n = vec![]; while n.len() < 4 { let j = b[i..].iter().position(|c| c.is_ascii_whitespace()).unwrap() + i; n.push(String::from_utf8_lossy(&b[i..j]).to_string()); i = j + 1; }
        let img = bss_scan::Image::new(n[1].parse().unwrap(), n[2].parse().unwrap(), b[i..].to_vec()).unwrap(); println!("{}", s.scan(img, c));
    }
}
