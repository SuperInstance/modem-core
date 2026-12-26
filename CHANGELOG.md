# Changelog

## 0.2.0

Fixes (some signatures changed: calls now return `Result`).

- ASK and PSK lost the signal at 4 or 8 samples per symbol; fewer than 9 is now refused.
- FSK demodulation is phase independent, so tones such as 1.5 cycles per symbol decode.
- QAM constellations now have average energy 1 (it was 0.5).
- `noise_generator` is now zero-mean.
- M-PSK theory at M=2 equals BPSK (it was twice as large); `erfc` is accurate in relative terms at high SNR.
- Error rates of empty or unequal sequences, out-of-range symbols and partial symbols are errors.
- Licence is MIT.
