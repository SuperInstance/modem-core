use modem_core::*;
use modem_core::{ber::ber_theoretical_mpsk, qam::qam_constellation};

#[test]
fn ask_round_trips_or_is_refused_at_every_rate() {
    let bits = [1u8, 0, 1, 1];
    for sps in 0..=40 {
        match ask_modulate(&bits, sps, 1.0) {
            Ok(s) => assert_eq!(ask_demodulate(&s, sps, 0.25).unwrap(), bits, "sps {sps}"),
            Err(_) => assert!(sps < 9, "sps {sps}"),
        }
    }
}

#[test]
fn psk_round_trips() {
    for m in [2u32, 4, 8] {
        let syms: Vec<u32> = (0..m).collect();
        for sps in [9, 16, 100] {
            assert_eq!(
                psk_demodulate(&psk_modulate(&syms, m, sps).unwrap(), m, sps).unwrap(),
                syms,
                "m {m} sps {sps}"
            );
        }
    }
    assert!(psk_modulate(&[1], 4, 8).is_err());
}

#[test]
fn fsk_round_trips_with_half_cycle_tones() {
    let mut x = 7u64;
    for _ in 0..200 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bits: Vec<u8> = (0..16).map(|i| ((x >> (i + 20)) & 1) as u8).collect();
        let (f0, f1) = (1.0 + (x % 5) as f64 * 0.5, 4.5 + (x % 3) as f64 * 0.25);
        let s = fsk_modulate(&bits, 32, f0, f1).unwrap();
        assert_eq!(fsk_demodulate(&s, 32, f0, f1).unwrap(), bits, "{f0} {f1}");
    }
}

#[test]
fn qam_has_unit_energy() {
    for m in [4u32, 16, 64, 256] {
        let e: f64 = qam_constellation(m)
            .unwrap()
            .iter()
            .map(|p| p.1 * p.1 + p.2 * p.2)
            .sum::<f64>()
            / m as f64;
        assert!((e - 1.0).abs() < 1e-12, "m {m}: {e}");
    }
}

#[test]
fn noise_has_zero_mean() {
    let n = noise_generator(100_000, 1.0, 42).unwrap();
    let mean = n.iter().sum::<f64>() / n.len() as f64;
    assert!(mean.abs() < 0.01, "{mean}");
}

#[test]
fn theory_matches_scipy() {
    // scipy.special.erfc: 0.5*erfc(sqrt(10**(db/10)))
    for (db, want) in [
        (0.0, 0.07864960352514258),
        (6.0, 0.002388290780932807),
        (12.0, 9.006010350628754e-09),
    ] {
        for got in [ber_theoretical_bpsk(db), ber_theoretical_mpsk(db, 2)] {
            assert!((got / want - 1.0).abs() < 1e-6, "{db}: {got} {want}");
        }
    }
}

#[test]
fn qam_demodulation_matches_nearest_point_search() {
    for m in [4u32, 9, 16, 64] {
        let points = qam_constellation(m).unwrap();
        let noise = noise_generator(4000, 1.8, m as u64).unwrap();
        let want: Vec<u32> = noise
            .chunks(2)
            .map(|p| {
                let d = |q: &(u32, f64, f64)| (p[0] - q.1).hypot(p[1] - q.2);
                points
                    .iter()
                    .min_by(|a, b| d(a).total_cmp(&d(b)))
                    .unwrap()
                    .0
            })
            .collect();
        assert_eq!(qam_demodulate(&noise, m).unwrap(), want, "m {m}");
    }
}

#[test]
fn impossible_input_is_an_error() {
    assert!(ber_compute(&[], &[]).is_err());
    assert!(ber_compute(&[1], &[]).is_err());
    assert!(ask_demodulate(&[0.0; 10], 9, 0.1).is_err());
    assert!(ask_modulate(&[1], usize::MAX, 1.0).is_err());
    assert!(psk_modulate(&[0], 0, 16).is_err());
    assert!(psk_modulate(&[2], 2, 16).is_err());
    assert!(psk_demodulate(&[0.0; 16], 4, 16).is_err());
    assert!(fsk_demodulate(&[f64::NAN; 16], 16, 1.0, 2.0).is_err());
    assert!(qam_constellation(1).is_err());
    assert!(noise_generator(usize::MAX, 1.0, 0).is_err());
}
