// r' is how fast r changes per simulation step, and r'' is how fast r' changes. At r = 1.5, r'' is zero. If r' is also zero, light circles the hole. This is the photon sphere, and the orbit is unstable.
// r: distance from the hole
// phi: angle around it

pub const RS: f64 = 1.0; // Schwarzschild radius
pub type State = [f64; 4]; // [r, phi, dr, dphi]

pub fn new_ray(x: f64, y: f64, dx: f64, dy: f64) -> State {
    let r = x.hypot(y);
    let phi = y.atan2(x); // angle of ray
    let dr = dx * phi.cos() + dy * phi.sin(); // speed of ray
    let dphi = (-dx * phi.sin() + dy * phi.cos()) / r; // sped of rotation
    [r, phi, dr, dphi]
}

pub fn geodesic(s: State) -> State {
    let [r, _, dr, dphi] = s;
    let d2r = (r - 1.5 * RS) * dphi * dphi;
    let d2phi = -2.0 * dr * dphi / r;
    [dr, dphi, d2r, d2phi]
}

fn add(a: State, b: State, k: f64) -> State {
    std::array::from_fn(|i| a[i] + b[i] * k) // a + k * b
}

// h are steps we are calculating
pub fn rk4(s: State, h: f64) -> State {
    let k1 = geodesic(s);
    let k2 = geodesic(add(s, k1, h / 2.0));
    let k3 = geodesic(add(s, k2, h / 2.0));
    let k4 = geodesic(add(s, k3, h));
    std::array::from_fn(|i| s[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn captured(b: f64) -> bool {
        let mut s = new_ray(-1000.0, b, 1.0, 0.0);
        for _ in 0..2_000_000 {
            s = rk4(s, (0.01 * s[0]).min(1.0).max(0.001) * 0.5); // smaller steps nearby
            if s[0] <= 1.001 * RS { return true; }
            if s[0] > 1100.0 { return false; }
        }
        true
    }

    #[test]
    fn critical_impact_parameter() {
        let (mut lo, mut hi) = (2.0, 3.5);
        for _ in 0..30 {
            let mid = (lo + hi) / 2.0;
            if captured(mid) { lo = mid } else { hi = mid }
        }
        println!("critical b = {lo:.4}");
        assert!((lo - 1.5 * 3f64.sqrt()).abs() < 0.01);
    }
}