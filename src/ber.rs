//! Bit Error Rate (BER) computation and theoretical curves.

use std::f64::consts::PI;

use crate::error::{require, ModemError};

/// Bit error rate: the fraction of positions that differ.
/// Empty or unequal-length sequences have no error rate and are refused.
pub fn ber_compute(transmitted: &[u8], received: &[u8]) -> Result<f64, ModemError> {
    require(
        transmitted.len() == received.len(),
        "sequences differ in length",
    )?;
    require(!transmitted.is_empty(), "nothing was compared")?;
    let errors = transmitted
        .iter()
        .zip(received)
        .filter(|(a, b)| a != b)
        .count();
    Ok(errors as f64 / transmitted.len() as f64)
}

/// Symbol error rate: the fraction of positions that differ.
/// Empty or unequal-length sequences have no error rate and are refused.
pub fn ser_compute(transmitted: &[u32], received: &[u32]) -> Result<f64, ModemError> {
    require(
        transmitted.len() == received.len(),
        "sequences differ in length",
    )?;
    require(!transmitted.is_empty(), "nothing was compared")?;
    let errors = transmitted
        .iter()
        .zip(received)
        .filter(|(a, b)| a != b)
        .count();
    Ok(errors as f64 / transmitted.len() as f64)
}

/// Theoretical BER for BPSK in AWGN: Q(sqrt(2·SNR))
/// Approximated using the complementary error function.
pub fn ber_theoretical_bpsk(snr_db: f64) -> f64 {
    let snr_lin = 10.0_f64.powf(snr_db / 10.0);
    q_function((2.0 * snr_lin).sqrt())
}

/// Theoretical BER for QPSK (same as BPSK per bit).
pub fn ber_theoretical_qpsk(snr_db: f64) -> f64 {
    ber_theoretical_bpsk(snr_db)
}

/// Gray-coded M-PSK bit error rate against Eb/N0 in dB.
///
/// Exact for `m` = 2 and the usual high-SNR approximation above 4.
/// Note that [`crate::psk_modulate`] numbers its points in natural order,
/// so this curve is not the bit error rate of those symbol numbers.
/// Returns NaN (not known) if `m < 2` or `snr_db` is NaN.
pub fn ber_theoretical_mpsk(snr_db: f64, m: u32) -> f64 {
    match m {
        0 | 1 => f64::NAN,
        2 => ber_theoretical_bpsk(snr_db),
        _ => {
            let snr_lin = 10.0_f64.powf(snr_db / 10.0);
            let log2m = (m as f64).log2();
            let arg = 2.0 * snr_lin * log2m * (PI / m as f64).sin().powi(2);
            (2.0 / log2m) * q_function(arg.sqrt())
        }
    }
}

fn q_function(x: f64) -> f64 {
    0.5 * erfc(x / std::f64::consts::SQRT_2)
}

/// Complementary error function, relative error below 1.2e-7
/// (Numerical Recipes, `erfcc`).
fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = [
        0.17087277,
        -0.82215223,
        1.48851587,
        -1.13520398,
        0.27886807,
        -0.18628806,
        0.09678418,
        0.37409196,
        1.00002368,
    ]
    .iter()
    .fold(0.0, |acc, &c| acc * t + c);
    let y = t * (-z * z - 1.26551223 + t * poly).exp();
    if x >= 0.0 {
        y
    } else {
        2.0 - y
    }
}

/// Generate a BER curve: list of (SNR_dB, BER) pairs.
pub fn ber_curve(snr_range_db: &[f64], ber_func: &dyn Fn(f64) -> f64) -> Vec<(f64, f64)> {
    snr_range_db
        .iter()
        .map(|&snr| (snr, ber_func(snr)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ber_zero_errors() {
        let tx = [1, 0, 1, 1, 0];
        let rx = [1, 0, 1, 1, 0];
        assert!((ber_compute(&tx, &rx).unwrap() - 0.0).abs() < 1e-14);
    }

    #[test]
    fn test_ber_all_errors() {
        let tx = [1, 0, 1, 0];
        let rx = [0, 1, 0, 1];
        assert!((ber_compute(&tx, &rx).unwrap() - 1.0).abs() < 1e-14);
    }

    #[test]
    fn test_ber_half_errors() {
        let tx = [1, 0, 1, 0];
        let rx = [0, 0, 1, 1];
        assert!((ber_compute(&tx, &rx).unwrap() - 0.5).abs() < 1e-14);
    }

    #[test]
    fn test_ber_empty() {
        assert!(ber_compute(&[], &[]).is_err());
    }

    #[test]
    fn test_ber_bpsk_decreasing() {
        // BER should decrease with increasing SNR
        let ber_0db = ber_theoretical_bpsk(0.0);
        let ber_5db = ber_theoretical_bpsk(5.0);
        let ber_10db = ber_theoretical_bpsk(10.0);
        assert!(
            ber_0db > ber_5db,
            "BER should decrease: {} > {}",
            ber_0db,
            ber_5db
        );
        assert!(
            ber_5db > ber_10db,
            "BER should decrease: {} > {}",
            ber_5db,
            ber_10db
        );
    }

    #[test]
    fn test_ber_bpsk_range() {
        let ber = ber_theoretical_bpsk(0.0);
        assert!(ber > 0.0 && ber < 1.0, "BER should be in (0,1): {}", ber);
    }

    #[test]
    fn test_ber_curve_length() {
        let snrs = [-5.0, 0.0, 5.0, 10.0, 15.0];
        let curve = ber_curve(&snrs, &ber_theoretical_bpsk);
        assert_eq!(curve.len(), 5);
    }

    #[test]
    fn test_ser_compute() {
        let tx = [0u32, 1, 2, 3];
        let rx = [0u32, 1, 2, 0];
        let ser = ser_compute(&tx, &rx).unwrap();
        assert!((ser - 0.25).abs() < 1e-14);
    }
}
