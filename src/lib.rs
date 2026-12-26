//! # Modem Core
//!
//! Digital modulation and demodulation: ASK, FSK, PSK, QAM
//! with constellation diagrams and BER analysis.

pub mod ask;
pub mod ber;
mod error;
pub mod fsk;
pub mod psk;
pub mod qam;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

pub use error::{ModemError, MAX_ORDER, MAX_SAMPLES};

pub use ask::{ask_demodulate, ask_modulate};
pub use ber::{ber_compute, ber_theoretical_bpsk, ber_theoretical_qpsk};
pub use fsk::{fsk_demodulate, fsk_modulate};
pub use psk::{psk_demodulate, psk_modulate, ConstellationPoint};
pub use qam::{qam_demodulate, qam_modulate};

/// Uniform, zero-mean test noise in `[-amplitude, amplitude)`.
///
/// The same seed gives the same samples. It is not Gaussian noise, so it does
/// not reproduce the theoretical BER curves in [`ber`].
pub fn noise_generator(n: usize, amplitude: f64, seed: u64) -> Result<Vec<f64>, ModemError> {
    error::finite("amplitude", amplitude)?;
    error::length(n, 1)?;
    let mut state = seed;
    Ok((0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let unit = (state >> 33) as f64 / (1u64 << 31) as f64;
            (2.0 * unit - 1.0) * amplitude
        })
        .collect())
}

/// Compute Euclidean distance between two complex numbers.
pub fn complex_distance(re1: f64, im1: f64, re2: f64, im2: f64) -> f64 {
    ((re1 - re2) * (re1 - re2) + (im1 - im2) * (im1 - im2)).sqrt()
}
