# modem-core

Digital modulation and demodulation in pure Rust.

## Features

- **ASK** — Amplitude Shift Keying with envelope detection
- **FSK** — Frequency Shift Keying with coherent detection
- **PSK** — Phase Shift Keying (BPSK, QPSK, M-PSK) with constellation analysis
- **QAM** — Quadrature Amplitude Modulation (square orders, 4 to 4096)
- **BER** — Bit Error Rate computation and theoretical curves

## Modules

| Module | Description |
|--------|-------------|
| `ask` | ASK modulation and demodulation |
| `fsk` | FSK modulation and demodulation |
| `psk` | PSK modulation, demodulation, constellation |
| `qam` | QAM modulation and demodulation |
| `ber` | BER computation and theoretical curves |

## Quick Start

```rust
use modem_core::{ber_compute, ber_theoretical_bpsk, psk_demodulate, psk_modulate};

# fn main() -> Result<(), modem_core::ModemError> {
let symbols = [0, 1, 0, 1, 1, 0];
let signal = psk_modulate(&symbols, 2, 100)?; // BPSK, 100 samples per symbol
let demod = psk_demodulate(&signal, 2, 100)?;
assert_eq!(demod, symbols);

let ber = ber_compute(&[0, 1, 1], &[0, 1, 0])?;
let theory = ber_theoretical_bpsk(10.0); // BER at Eb/N0 = 10 dB
assert!(theory < ber);
# Ok(())
# }
```

## Limits

- ASK and PSK put four carrier cycles in each symbol, so they need at least 9 samples per symbol.
- FSK tones are in cycles per symbol and must lie below half the sample count.
- PSK and QAM symbols are numbered in natural order, not Gray coded.
- `noise_generator` is uniform noise, not Gaussian.
- Bad input returns `ModemError`. One call makes at most 2^24 samples.

## Install

```toml
[dependencies]
modem-core = "0.2"
```

## License

MIT
