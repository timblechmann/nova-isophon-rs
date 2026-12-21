# nova-isophon

`#![no_std]` Rust crate for lookup of ISO 226:2023 equal-loudness contours and the ITU-R BS.1770-5 K-weighting response, using [`nova-sonometry`](https://github.com/timblechmann/nova-sonometry-rs) unit types (`Frequency<T, Hertz>`, `Decibel<T>`) generic over `f32` and `f64`.

## Features

| Feature | Default | Description |
| --- | --- | --- |
| `std` | yes | Uses standard library float math |
| `libm` | no | Enables `no_std` math via `libm` (enable with `--no-default-features`) |
| `serde` | no | `Serialize`/`Deserialize` for `Phon`/`Spl` in transparent scalar form; forwards `nova-sonometry/serde` |

One of `std` or `libm` must be enabled. Both are forwarded to `nova-sonometry`.

## API Reference

### ISO 226:2023 (`iso226`)

Pure-tone contours for frontal free-field listening by otologically normal listeners aged 18–25, from Formula (1)/(2) and Table 1 of ISO 226:2023.

- `spl(frequency, Phon) -> Result<Spl<T>, Error>`: dB SPL producing the given loudness level. At 1 kHz the result equals the phon value.
- `phon(frequency, Spl) -> Result<Phon<T>, Error>`: loudness level of a tone at the given SPL. Algebraic inverse of `spl`.
- `threshold(frequency) -> Result<Spl<T>, Error>`: hearing threshold `T_f`. This is a separate contour and is **not** labelled the 0 phon contour.
- `preferred_frequencies::<T>() -> [Frequency<T>; 29]`: the ISO 266 frequencies tabulated by the standard (20 Hz–12.5 kHz).

Units: `Phon<T>` (loudness level) and `Spl<T>` (dB SPL re 20 µPa) are transparent newtypes with `new`/`get`. `Spl::to_decibel()` / `Spl::from_decibel()` preserve the numeric value; the caller asserts the dB SPL context (never dBFS). With the `serde` feature both serialize transparently as the bare inner number.

Validity, enforced with errors rather than extrapolation or clamping:

- Frequency: 20 Hz–12.5 kHz.
- Loudness: 20–90 phon up to 4 kHz, 20–80 phon above 4 kHz (the 4–5 kHz gap uses 80 phon). Outside 20–90/80 phon the standard's data are absent or informative only.

The standard specifies no interpolation between tabulated frequencies. For other frequencies `(α_f, L_U, T_f)` are interpolated linearly in `log10(frequency)` — a library estimate, not part of the standard.

### K-weighting (`k_weighting`)

- `response(frequency) -> Result<Decibel<T>, Error>`: raw gain of the two-stage BS.1770-5 Annex 1 pre-filter evaluated with its published 48 kHz coefficients; valid 0–24 kHz. DC returns −∞ dB (high-pass zero).

No LKFS offset (−0.691) and no 1 kHz normalization are applied. K-weighting is a fixed programme-metering filter response, not an equal-loudness contour, and this function alone is not an LUFS/LKFS meter. Other sample rates are not covered: the coefficients are specified at 48 kHz.

## Example

```
use nova_isophon::{iso226, k_weighting, Phon};
use nova_sonometry::Frequency;

let spl = iso226::spl(Frequency::hertz(100.0_f64), Phon::new(40.0)).unwrap(); // ≈ 64.2 dB SPL
let phon = iso226::phon(Frequency::hertz(100.0_f64), spl).unwrap();           // ≈ 40 phon
let gain = k_weighting::response(Frequency::hertz(1_000.0_f64)).unwrap();     // ≈ +0.698 dB
```

Run the walkthrough example with:

```
cargo run --example iso226
```

## Limitations

- ISO 226 describes **pure tones** in a free field. It does not predict broadband loudness (see ISO 532), headphone levels, or individual hearing. Headphone playback is uncalibrated: absolute SPL assumes the caller anchors their level to SPL.
- Contour difference (loudness compensation) and any sample-rate-specific K-filter design are outside this crate's lookup scope.

## References

- ISO 226:2023, *Acoustics — Normal equal-loudness-level contours*, Table 1, Formulae (1)–(2), Annex B.
- Suzuki, Takeshima & Kurakata, "Revision of ISO 226 from 2003 to 2023 edition", *Acoustics Science and Technology* 45(1) (2024) — background on the 2023 revision; the 2003 edition is superseded and not implemented here.
- ITU-R BS.1770-5 (11/2023), Annex 1, Tables 1–2 (K-weighting at 48 kHz).

Note: numerical tables from ISO standards are reproduced here for implementation.
