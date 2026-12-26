//! Errors and the limits on input sizes.

/// Largest number of samples one call will produce (2^24).
pub const MAX_SAMPLES: usize = 1 << 24;
/// Largest constellation order for PSK and QAM.
pub const MAX_ORDER: u32 = 1 << 12;

/// Why a call was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModemError {
    /// A parameter is outside what the scheme can represent.
    Invalid(&'static str),
    /// The output would be longer than [`MAX_SAMPLES`].
    TooLarge,
}

impl std::fmt::Display for ModemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModemError::Invalid(why) => write!(f, "invalid input: {why}"),
            ModemError::TooLarge => write!(f, "output would exceed {MAX_SAMPLES} samples"),
        }
    }
}

impl std::error::Error for ModemError {}

pub(crate) fn require(ok: bool, why: &'static str) -> Result<(), ModemError> {
    if ok {
        Ok(())
    } else {
        Err(ModemError::Invalid(why))
    }
}

pub(crate) fn finite(why: &'static str, x: f64) -> Result<(), ModemError> {
    require(x.is_finite(), why)
}

pub(crate) fn length(symbols: usize, per_symbol: usize) -> Result<usize, ModemError> {
    symbols
        .checked_mul(per_symbol)
        .filter(|&n| n <= MAX_SAMPLES)
        .ok_or(ModemError::TooLarge)
}

/// A received signal: a whole number of symbols, all samples finite.
pub(crate) fn frames(signal: &[f64], per_symbol: usize) -> Result<(), ModemError> {
    require(per_symbol > 0, "samples per symbol is zero")?;
    require(
        signal.len().is_multiple_of(per_symbol),
        "signal ends inside a symbol",
    )?;
    require(signal.iter().all(|x| x.is_finite()), "sample is not finite")
}
