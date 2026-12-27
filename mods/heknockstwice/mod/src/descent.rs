//! Shared timing for the escape, in server ticks remaining.
pub const FIVE: i64 = 5 * 60 * 20;
pub const THREE: i64 = 3 * 60 * 20;
pub const ONE: i64 = 60 * 20;
pub const FULL: i64 = 7 * 60 * 20;

pub fn pursuit(left: i64) -> bool {
    match left {
        1..=ONE => (ONE - left) % 500 == 0,
        _ if left > ONE && left <= THREE => (THREE - left) % 980 == 0,
        _ if left > THREE && left <= FIVE => (FIVE - left) % 1100 == 400,
        _ => false,
    }
}

pub fn descent(left: i64) -> f32 {
    let t = ((THREE - left) as f32 / (THREE - ONE) as f32).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn finale(left: i64) -> f32 {
    ((ONE - left) as f32 / ONE as f32).clamp(0., 1.)
}

// One stable roll per visit, including when a saved escape resumes.
pub fn giant(who: u128, end: i64) -> bool {
    let x = (who as u64) ^ ((who >> 64) as u64) ^ end as u64;
    let bits = x.wrapping_mul(0x9e3779b97f4a7c15);
    (bits ^ (bits >> 32)) % 14 == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_boundaries() {
        assert!((FIVE + 1..=FULL).all(|t| !pursuit(t)));
        assert_eq!(descent(THREE), 0.);
        assert_eq!(descent(ONE), 1.);
        assert_eq!(finale(ONE), 0.);
        assert_eq!(finale(0), 1.);
        assert!(pursuit(ONE) && !pursuit(0));
        assert!((1..=FULL).all(|t| descent(t) <= descent(t - 1)));
        assert!((1..ONE).filter(|&t| pursuit(t)).count() >= 2);
    }
    #[test]
    fn distant_watcher_is_rare() {
        let n = (0..14000).filter(|&end| giant(123, end)).count();
        assert!((850..1150).contains(&n));
    }
}
