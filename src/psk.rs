//! Phase Shift Keying (PSK) modulation and demodulation.
//! Supports BPSK, QPSK, and M-PSK.

use crate::error::{frames, length, require, ModemError, MAX_ORDER};
use std::f64::consts::PI;

/// A constellation point with real and imaginary components.
#[derive(Debug, Clone, Copy)]
pub struct ConstellationPoint {
    pub symbol: u32,
    pub re: f64,
    pub im: f64,
}

/// The `m` points of the constellation, in natural (not Gray) order.
pub fn psk_constellation(m: u32) -> Result<Vec<ConstellationPoint>, ModemError> {
    require(
        (2..=MAX_ORDER).contains(&m),
        "PSK order is not between 2 and 4096",
    )?;
    Ok((0..m)
        .map(|k| {
            let angle = 2.0 * PI * k as f64 / m as f64;
            ConstellationPoint {
                symbol: k,
                re: angle.cos(),
                im: angle.sin(),
            }
        })
        .collect())
}

/// PSK modulate with four carrier cycles per symbol (at least 9 samples).
pub fn psk_modulate(
    symbols: &[u32],
    m: u32,
    samples_per_symbol: usize,
) -> Result<Vec<f64>, ModemError> {
    let constellation = psk_constellation(m)?;
    require(samples_per_symbol >= 9, "fewer than 9 samples per symbol")?;
    require(
        symbols.iter().all(|&s| s < m),
        "symbol is not below the order",
    )?;
    let mut signal = Vec::with_capacity(length(symbols.len(), samples_per_symbol)?);
    for &sym in symbols {
        let point = constellation[sym as usize];
        for i in 0..samples_per_symbol {
            let t = i as f64 / samples_per_symbol as f64;
            let (s, c) = (2.0 * PI * 4.0 * t).sin_cos();
            signal.push(point.re * c - point.im * s);
        }
    }
    Ok(signal)
}

/// Correlate each symbol with the carrier and pick the nearest phase.
/// An all-zero symbol carries no phase and is an error.
pub fn psk_demodulate(
    signal: &[f64],
    m: u32,
    samples_per_symbol: usize,
) -> Result<Vec<u32>, ModemError> {
    require(samples_per_symbol >= 9, "fewer than 9 samples per symbol")?;
    require(
        (2..=MAX_ORDER).contains(&m),
        "PSK order is not between 2 and 4096",
    )?;
    frames(signal, samples_per_symbol)?;
    signal
        .chunks(samples_per_symbol)
        .map(|chunk| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, &x) in chunk.iter().enumerate() {
                let t = i as f64 / samples_per_symbol as f64;
                let (s, c) = (2.0 * PI * 4.0 * t).sin_cos();
                re += x * c;
                im -= x * s;
            }
            require(re != 0.0 || im != 0.0, "symbol has no carrier")?;
            let turns = f64::atan2(im, re) / (2.0 * PI);
            Ok((turns * m as f64).round().rem_euclid(m as f64) as u32)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bpsk_constellation() {
        let c = psk_constellation(2).unwrap();
        assert_eq!(c.len(), 2);
        assert!((c[0].re - 1.0).abs() < 1e-14);
        assert!((c[1].re + 1.0).abs() < 1e-14);
    }

    #[test]
    fn test_qpsk_constellation() {
        let c = psk_constellation(4).unwrap();
        assert_eq!(c.len(), 4);
        // All points should be on unit circle
        for p in &c {
            let r = p.re.hypot(p.im);
            assert!((r - 1.0).abs() < 1e-14, "Point not on unit circle: r={}", r);
        }
    }

    #[test]
    fn test_bpsk_roundtrip() {
        let symbols = [0, 1, 0, 1, 1, 0, 0, 1];
        let signal = psk_modulate(&symbols, 2, 100).unwrap();
        let demod = psk_demodulate(&signal, 2, 100).unwrap();
        assert_eq!(demod, symbols);
    }

    #[test]
    fn test_qpsk_roundtrip() {
        let symbols = [0, 1, 2, 3, 0, 2, 1, 3];
        let signal = psk_modulate(&symbols, 4, 100).unwrap();
        let demod = psk_demodulate(&signal, 4, 100).unwrap();
        assert_eq!(demod, symbols);
    }

    #[test]
    fn test_psk_8psk_constellation() {
        let c = psk_constellation(8).unwrap();
        assert_eq!(c.len(), 8);
        // Adjacent points should be 45° apart
        let angle0 = c[0].im.atan2(c[0].re);
        let angle1 = c[1].im.atan2(c[1].re);
        let diff = (angle1 - angle0).abs();
        assert!(
            (diff - PI / 4.0).abs() < 1e-14,
            "8-PSK spacing should be 45°: {}",
            diff
        );
    }

    #[test]
    fn test_psk_signal_length() {
        let symbols = [0, 1, 2];
        let signal = psk_modulate(&symbols, 4, 50).unwrap();
        assert_eq!(signal.len(), 150);
    }

    #[test]
    fn test_bpsk_antipodal() {
        let c = psk_constellation(2).unwrap();
        let dist = crate::complex_distance(c[0].re, c[0].im, c[1].re, c[1].im);
        assert!((dist - 2.0).abs() < 1e-14, "BPSK points should be 2 apart");
    }
}
