//! Amplitude Shift Keying (ASK) modulation and demodulation.

use crate::error::{finite, frames, length, require, ModemError};

/// Carrier cycles in each symbol period.
const CYCLES: f64 = 4.0;
/// Fewest samples per symbol that can hold the carrier.
pub const MIN_SAMPLES_PER_SYMBOL: usize = 9;

/// ASK modulate a bit sequence.
///
/// # Arguments
/// * `bits` - Input bits (0 or 1)
/// * `samples_per_symbol` - Samples per symbol period, at least 9 (four carrier cycles)
/// * `amplitude` - Carrier amplitude for bit '1'
pub fn ask_modulate(
    bits: &[u8],
    samples_per_symbol: usize,
    amplitude: f64,
) -> Result<Vec<f64>, ModemError> {
    require(
        samples_per_symbol >= MIN_SAMPLES_PER_SYMBOL,
        "fewer than 9 samples per symbol",
    )?;
    require(bits.iter().all(|&b| b <= 1), "bit is not 0 or 1")?;
    finite("amplitude is not finite", amplitude)?;
    let mut signal = Vec::with_capacity(length(bits.len(), samples_per_symbol)?);
    for &bit in bits {
        let a = if bit == 1 { amplitude } else { 0.0 };
        for i in 0..samples_per_symbol {
            let t = i as f64 / samples_per_symbol as f64;
            signal.push(a * (2.0 * std::f64::consts::PI * CYCLES * t).sin());
        }
    }
    Ok(signal)
}

/// ASK demodulate a signal by the mean square of each symbol.
///
/// A symbol is 1 when its mean square is above `threshold`. A clean '1' of
/// amplitude `a` has mean square `a * a / 2`.
pub fn ask_demodulate(
    signal: &[f64],
    samples_per_symbol: usize,
    threshold: f64,
) -> Result<Vec<u8>, ModemError> {
    require(
        samples_per_symbol >= MIN_SAMPLES_PER_SYMBOL,
        "fewer than 9 samples per symbol",
    )?;
    finite("threshold is not finite", threshold)?;
    frames(signal, samples_per_symbol)?;
    Ok(signal
        .chunks(samples_per_symbol)
        .map(|s| {
            let energy = s.iter().map(|x| x * x).sum::<f64>() / s.len() as f64;
            u8::from(energy > threshold)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ask_modulate_length() {
        let bits = [1, 0, 1, 1, 0];
        let signal = ask_modulate(&bits, 10, 1.0).unwrap();
        assert_eq!(signal.len(), 50);
    }

    #[test]
    fn test_ask_bit0_is_silent() {
        let bits = [0];
        let signal = ask_modulate(&bits, 10, 1.0).unwrap();
        for &s in &signal {
            assert!(s.abs() < 1e-14, "Bit 0 should produce silence");
        }
    }

    #[test]
    fn test_ask_bit1_has_energy() {
        let bits = [1];
        let signal = ask_modulate(&bits, 100, 1.0).unwrap();
        let energy: f64 = signal.iter().map(|x| x * x).sum();
        assert!(energy > 0.0, "Bit 1 should have energy");
    }

    #[test]
    fn test_ask_roundtrip() {
        let bits: [u8; 8] = [1, 0, 1, 1, 0, 0, 1, 0];
        let signal = ask_modulate(&bits, 100, 1.0).unwrap();
        let demod = ask_demodulate(&signal, 100, 0.1).unwrap();
        assert_eq!(demod, bits);
    }

    #[test]
    fn test_ask_roundtrip_noisy() {
        let bits: [u8; 8] = [1, 0, 1, 1, 0, 0, 1, 0];
        let signal = ask_modulate(&bits, 100, 1.0).unwrap();
        // Add noise
        let noisy: Vec<f64> = signal
            .iter()
            .enumerate()
            .map(|(i, &s)| s + 0.1 * ((i as f64 * 3.7).sin() * 2.3 + (i as f64 * 1.1).cos()))
            .collect();
        let demod = ask_demodulate(&noisy, 100, 0.1).unwrap();
        // Should mostly survive with low noise
        let errors: usize = demod
            .iter()
            .zip(bits.iter())
            .filter(|(&a, &b)| a != b)
            .count();
        assert!(errors <= 2, "Too many errors: {}", errors);
    }
}
