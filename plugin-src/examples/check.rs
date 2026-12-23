//! check scan.stl model.stl [tile folder]: the numbers the plugin should give, without SolidCraft.
use deviation_check::engine::*; use std::io::Read; use std::time::Instant;
fn read(p: &str) -> Soup { let mut f = std::fs::File::open(p).unwrap(); let mut r = StlReader::new(); let mut b = vec![0u8; 1 << 20]; loop { let n = f.read(&mut b).unwrap(); if n == 0 { break; } r.push(&b[..n]).unwrap(); } r.end_object().unwrap(); r.finish() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let w = Instant::now(); let r = read(&a[1]); let t = read(&a[2]).refine(1.4, 6_000_000); println!("{:6.1} s  read {} + {} triangles, facing {:?} {:?}", w.elapsed().as_secs_f64(), r.t.len(), t.t.len(), r.facing, t.facing);
    let k = Scale::default();
    for side in [Side::Scan, Side::Model] {
        let (src, tgt) = if side == Side::Scan { (&r, &t) } else { (&t, &r) }; let tree = Target::new(tgt, 500.0); println!("{:6.1} s  tree", w.elapsed().as_secs_f64()); let c = Comparison::run(src, &tree, &tgt.facing, side, |_| true).unwrap(); drop(tree); let s = c.stats(&k);
        println!("{:6.1} s  {side:?}: within {:.2}% above {:.2}% below {:.2}% median {:.4} p95 {:.4} rms {:.4} max +{:.3}/{:.3} no data {:.2}% points {}", w.elapsed().as_secs_f64(), s.in_pct, s.above_pct, s.below_pct, s.median, s.p95, s.rms, s.max, s.min, s.no_data_pct, s.points);
        if side == Side::Scan { let n = tiles(src, &c, &k, 1 << 20, |i, b| { if let Some(d) = a.get(3) { std::fs::create_dir_all(d).unwrap(); std::fs::write(format!("{d}/scan-{i:03}.ply"), &b)?; } assert!(b.len() <= 1 << 20); Ok::<_, std::io::Error>(()) }).unwrap(); println!("{:6.1} s  {n} tiles", w.elapsed().as_secs_f64()); }
    }
}
