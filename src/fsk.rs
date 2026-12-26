//! Frequency Shift Keying (FSK) modulation and demodulation.

use crate::error::{frames, length, require, ModemError};
use std::f64::consts::PI;

fn check(samples_per_symbol: usize, freq0: f64, freq1: f64) -> Result<(), ModemError> {
    require(samples_per_symbol >= 4, "fewer than 4 samples per symbol")?;
    let nyquist = samples_per_symbol as f64 / 2.0;
    let ok = |f: f64| f > 0.01 && f < nyquist - 0.01;
    require(
        ok(freq0) && ok(freq1),
        "tone is not between 0 and the Nyquist frequency",
    )?;
    require((freq0 - freq1).abs() >= 0.1, "tones are too close")
}

/// Continuous-phase FSK. `freq0` and `freq1` are in cycles per symbol.
pub fn fsk_modulate(
    bits: &[u8],
    samples_per_symbol: usize,
    freq0: f64,
    freq1: f64,
) -> Result<Vec<f64>, ModemError> {
    check(samples_per_symbol, freq0, freq1)?;
    require(bits.iter().all(|&b| b <= 1), "bit is not 0 or 1")?;
    let mut signal = Vec::with_capacity(length(bits.len(), samples_per_symbol)?);
    let mut phase: f64 = 0.0;
    for &bit in bits {
        let freq = if bit == 1 { freq1 } else { freq0 };
        for _ in 0..samples_per_symbol {
            signal.push(phase.sin());
            phase = (phase + 2.0 * PI * freq / samples_per_symbol as f64).rem_euclid(2.0 * PI);
        }
    }
    Ok(signal)
}

/// Energy of the least-squares fit of a tone, of any phase, to `symbol`.
fn tone_energy(symbol: &[f64], freq: f64) -> f64 {
    let (mut cc, mut ss, mut cs, mut xc, mut xs) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (i, &x) in symbol.iter().enumerate() {
        let (s, c) = (2.0 * PI * freq * i as f64 / symbol.len() as f64).sin_cos();
        cc += c * c;
        ss += s * s;
        cs += c * s;
        xc += x * c;
        xs += x * s;
    }
    (xc * xc * ss - 2.0 * xc * xs * cs + xs * xs * cc) / (cc * ss - cs * cs)
}

/// Non-coherent FSK detection: each symbol goes to the tone that fits it better,
/// whatever phase the tone starts at.
pub fn fsk_demodulate(
    signal: &[f64],
    samples_per_symbol: usize,
    freq0: f64,
    freq1: f64,
) -> Result<Vec<u8>, ModemError> {
    check(samples_per_symbol, freq0, freq1)?;
    frames(signal, samples_per_symbol)?;
    Ok(signal
        .chunks(samples_per_symbol)
        .map(|s| u8::from(tone_energy(s, freq1) > tone_energy(s, freq0)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fsk_modulate_length() {
        let bits = [1, 0, 1];
        let signal = fsk_modulate(&bits, 100, 2.0, 6.0).unwrap();
        assert_eq!(signal.len(), 300);
    }

    #[test]
    fn test_fsk_roundtrip() {
        let bits = [1, 0, 1, 0, 1, 1, 0, 0];
        let signal = fsk_modulate(&bits, 100, 2.0, 6.0).unwrap();
        let demod = fsk_demodulate(&signal, 100, 2.0, 6.0).unwrap();
        assert_eq!(demod, bits);
    }

    #[test]
    fn test_fsk_different_frequencies() {
        let signal0 = fsk_modulate(&[0], 200, 2.0, 8.0).unwrap();
        let signal1 = fsk_modulate(&[1], 200, 2.0, 8.0).unwrap();
        // The two signals should be different
        let diff: f64 = signal0
            .iter()
            .zip(signal1.iter())
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        assert!(diff > 1.0, "FSK signals should differ for different bits");
    }

    #[test]
    fn test_fsk_all_zeros() {
        let bits = [0, 0, 0, 0];
        let signal = fsk_modulate(&bits, 100, 2.0, 6.0).unwrap();
        let demod = fsk_demodulate(&signal, 100, 2.0, 6.0).unwrap();
        assert_eq!(demod, bits);
    }

    #[test]
    fn test_fsk_all_ones() {
        let bits = [1, 1, 1, 1];
        let signal = fsk_modulate(&bits, 100, 2.0, 6.0).unwrap();
        let demod = fsk_demodulate(&signal, 100, 2.0, 6.0).unwrap();
        assert_eq!(demod, bits);
    }
}
