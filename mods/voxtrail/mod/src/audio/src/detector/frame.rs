//! What one stretch of sound measures, safe from clipped and torn samples.

/// Smallest amplitude counted as signal, -180 dBFS: no level is ever minus infinity.
const SILENCE: f32 = 1e-9;

/// A sample as it may be used: a hot input exceeds 1, a torn buffer holds NaN.
pub fn sound(sample: f32) -> f32 {
    if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 }
}

/// Mean energy and the largest amplitude.
pub fn measure(samples: &[f32]) -> (f32, f32) {
    let (mut sum, mut peak) = (0.0, 0.0_f32);
    for &sample in samples {
        let sample = sound(sample);
        sum += sample * sample;
        peak = peak.max(sample.abs());
    }
    (sum / samples.len().max(1) as f32, peak)
}

/// Decibels below full scale of a mean energy.
pub fn dbfs(energy: f32) -> f32 {
    10.0 * energy.max(SILENCE * SILENCE).log10()
}

pub fn gain_of(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipped_torn_and_silent_frames_are_harmless() {
        // Past full scale counts as full scale, not as more energy.
        assert_eq!(measure(&[4.0, -9.0, 2.5, -3.0]), (1.0, 1.0));
        assert_eq!(dbfs(1.0), 0.0);
        assert_eq!(measure(&[0.25, -4.0, f32::NAN]).1, 1.0);
        // Torn samples count as nothing: taken for a loud frame they would open the microphone.
        assert_eq!(measure(&[0.5, f32::NAN, 0.5, f32::INFINITY]).0, 0.125);
        assert!(dbfs(0.0) < -100.0 && dbfs(0.0).is_finite());
        assert_eq!(measure(&[]), (0.0, 0.0));
    }
}
