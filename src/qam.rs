//! Quadrature Amplitude Modulation (QAM) modulation and demodulation.

use crate::error::{length, require, ModemError, MAX_ORDER};

/// Square QAM points `(symbol, re, im)` with average energy 1, in row order
/// (not Gray coded). `m` is 4, 9, 16, ... up to 4096.
pub fn qam_constellation(m: u32) -> Result<Vec<(u32, f64, f64)>, ModemError> {
    require(
        (4..=MAX_ORDER).contains(&m),
        "QAM order is not between 4 and 4096",
    )?;
    let sq = (m as f64).sqrt() as u32;
    require(sq * sq == m, "QAM order is not a perfect square")?;
    let spacing = (6.0 / (m - 1) as f64).sqrt();
    let half = (sq - 1) as f64 / 2.0;
    Ok((0..m)
        .map(|sym| {
            let re = ((sym % sq) as f64 - half) * spacing;
            let im = ((sym / sq) as f64 - half) * spacing;
            (sym, re, im)
        })
        .collect())
}

/// Map symbols to interleaved `[re, im, re, im, ...]` values.
pub fn qam_modulate(symbols: &[u32], m: u32) -> Result<Vec<f64>, ModemError> {
    let constellation = qam_constellation(m)?;
    require(
        symbols.iter().all(|&s| s < m),
        "symbol is not below the order",
    )?;
    let mut signal = Vec::with_capacity(length(symbols.len(), 2)?);
    for &sym in symbols {
        let (_, re, im) = constellation[sym as usize];
        signal.push(re);
        signal.push(im);
    }
    Ok(signal)
}

/// Nearest constellation point for each `[re, im]` pair.
pub fn qam_demodulate(signal: &[f64], m: u32) -> Result<Vec<u32>, ModemError> {
    let constellation = qam_constellation(m)?;
    crate::error::frames(signal, 2)?;
    // The grid is square, so each axis can be rounded on its own.
    let sq = (m as f64).sqrt() as u32;
    let origin = constellation[0].1;
    let spacing = constellation[1].1 - origin;
    let level = |x: f64| ((x - origin) / spacing).round().clamp(0.0, (sq - 1) as f64) as u32;
    Ok(signal
        .chunks(2)
        .map(|p| level(p[1]) * sq + level(p[0]))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qam16_constellation_size() {
        let c = qam_constellation(16).unwrap();
        assert_eq!(c.len(), 16);
    }

    #[test]
    fn test_qam4_constellation() {
        let c = qam_constellation(4).unwrap();
        assert_eq!(c.len(), 4);
        // 4-QAM is same as QPSK essentially
    }

    #[test]
    fn test_qam16_roundtrip() {
        let symbols = [0, 5, 10, 15, 3, 7, 11, 12];
        let signal = qam_modulate(&symbols, 16).unwrap();
        let demod = qam_demodulate(&signal, 16).unwrap();
        assert_eq!(demod, symbols);
    }

    #[test]
    fn test_qam4_roundtrip() {
        let symbols = [0, 1, 2, 3, 0, 2, 1, 3];
        let signal = qam_modulate(&symbols, 4).unwrap();
        let demod = qam_demodulate(&signal, 4).unwrap();
        assert_eq!(demod, symbols);
    }

    #[test]
    fn test_qam64_roundtrip() {
        let symbols = [0, 15, 30, 45, 63, 32, 10, 50];
        let signal = qam_modulate(&symbols, 64).unwrap();
        let demod = qam_demodulate(&signal, 64).unwrap();
        assert_eq!(demod, symbols);
    }

    #[test]
    fn test_qam_signal_length() {
        let symbols = [0, 1, 2];
        let signal = qam_modulate(&symbols, 16).unwrap();
        assert_eq!(signal.len(), 6); // 3 symbols * 2 (I,Q)
    }

    #[test]
    fn test_qam_symmetry() {
        let c = qam_constellation(16).unwrap();
        // Check that constellation has symmetric points
        let mut sum_re = 0.0;
        let mut sum_im = 0.0;
        for (_, re, im) in &c {
            sum_re += re;
            sum_im += im;
        }
        assert!(
            sum_re.abs() < 1e-10,
            "Constellation should be centered: sum_re={}",
            sum_re
        );
        assert!(
            sum_im.abs() < 1e-10,
            "Constellation should be centered: sum_im={}",
            sum_im
        );
    }

    #[test]
    fn test_qam_invalid_order() {
        assert!(qam_constellation(8).is_err());
    }
}
