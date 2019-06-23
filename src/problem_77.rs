fn a(n: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    (two_pi * (n / n.ln()).sqrt() / (3.0_f64).sqrt()).exp()
}

pub fn solve() -> Option<(i32, f64)> {
    for i in 2.. {
        let digits = a(i as f64);
        if digits > 5000.0 {
            return Some((i, digits));
        }
    }
    None
}
