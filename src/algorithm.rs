//! TMK+PDQF temporal pooling and little-endian TMK1 feature-vector files.
//! The caller supplies 64×64 RGB frames resampled to 15 fps in display order.
use crate::Rgb;
use perceptual_pdq as pdq;
use std::f64::consts::TAU;

// Poullot parameters (beta = 32) from Meta's ThreatExchange tmk/cpp/algo/tmkfv.cpp.
const PERIODS: [u32; 4] = [2731, 4391, 9767, 14653];
#[allow(clippy::excessive_precision)]
#[rustfmt::skip]
const WEIGHTS: [f32; 32] = [
    0.0708041893112,    0.13937789309,     0.132897260304,    0.122765735552,
    0.109878684888,     0.09529606433,     0.0800986647852,   0.0652590650356,
    0.0515478238322,    0.0394851531195,   0.0293374252025,   0.0211492623679,
    0.0147973073245,    0.0100512818746,   0.0066306408014,   0.00424947117334,
    0.0026467615764,    0.00160270959695,  0.000943882629639, 0.000540841638603,
    0.000301633183798,  0.000163800158855, 8.66454753015e-05, 4.46626303151e-05,
    2.24429442235e-05,  1.09982139799e-05, 5.25823487999e-06, 2.45358229988e-06,
    1.11781474895e-06,  4.97406489221e-07, 2.16265487234e-07, 9.19087006565e-08,
];
const BINS: usize = PERIODS.len() * WEIGHTS.len();
const DIM: usize = 256;
type Feature = [f32; DIM];

pub fn hash(frames: &[Rgb<'_>]) -> Vec<u8> {
    pool(
        frames.iter().map(|frame| {
            pdq::features(frame.pixels.try_into().expect("validated 64x64 RGB8 frame"))
        }),
    )
}

fn normalize(v: &mut Feature) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        for x in v {
            *x /= norm;
        }
    }
}

fn pool(features: impl ExactSizeIterator<Item = Feature>) -> Vec<u8> {
    let count = features.len();
    let mut mean = [0.0; DIM];
    let mut cos = vec![[0.0_f32; DIM]; BINS];
    let mut sin = vec![[0.0_f32; DIM]; BINS];
    for (t, mut frame) in features.enumerate() {
        // Level 1 averages raw PDQF. Level 2 projects unit vectors in time.
        for (sum, x) in mean.iter_mut().zip(&frame) {
            *sum += x;
        }
        normalize(&mut frame);
        for (p, period) in PERIODS.iter().enumerate() {
            let start = p * WEIGHTS.len();
            for (sum, x) in cos[start].iter_mut().zip(&frame) {
                *sum += x;
            }
            for j in 1..WEIGHTS.len() {
                let phase = TAU * j as f64 * t as f64 / *period as f64;
                let (s, c) = phase.sin_cos();
                let (cos_bin, sin_bin) = (&mut cos[start + j], &mut sin[start + j]);
                // The reference promotes each multiply and add to double, then
                // rounds back to float once per frame.
                for k in 0..DIM {
                    let x = frame[k] as f64;
                    cos_bin[k] = (cos_bin[k] as f64 + x * c) as f32;
                    sin_bin[k] = (sin_bin[k] as f64 + x * s) as f32;
                }
            }
        }
    }

    let header = 32 + 4 * (PERIODS.len() + WEIGHTS.len());
    let mut out = Vec::with_capacity(header + 4 * DIM * (1 + 2 * BINS));
    out.extend_from_slice(b"TMK1FVECPDQF");
    for field in [
        15,
        PERIODS.len() as u32,
        WEIGHTS.len() as u32,
        DIM as u32,
        count as u32,
    ] {
        out.extend_from_slice(&field.to_le_bytes());
    }
    for period in PERIODS {
        out.extend_from_slice(&period.to_le_bytes());
    }
    for weight in WEIGHTS {
        out.extend_from_slice(&weight.to_le_bytes());
    }
    for sum in mean {
        out.extend_from_slice(&(sum / count.max(1) as f32).to_le_bytes());
    }
    // All cosine bins precede the sine bins, including zero-frequency sine.
    for (bin, weight) in cos.iter_mut().chain(&mut sin).zip(WEIGHTS.iter().cycle()) {
        normalize(bin);
        let scale = weight.sqrt();
        for x in bin {
            out.extend_from_slice(&(*x * scale).to_le_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporal_bins_match_feat2tmk() {
        // Values from C++ feat2tmk on 41 deterministic, unnormalized vectors.
        let out = pool(
            (0..41)
                .map(|i| std::array::from_fn(|k| ((17 * i + 3 * k + i * k) % 311) as f32 - 155.0)),
        );
        assert_eq!(out.len(), 263_344);
        assert_eq!(&out[..12], b"TMK1FVECPDQF");
        for (i, expected) in [15_u32, 4, 32, 256, 41, 2731, 4391, 9767, 14653]
            .iter()
            .enumerate()
        {
            assert_eq!(&out[12 + i * 4..16 + i * 4], &expected.to_le_bytes());
        }
        for (row, expected) in [
            (0, -12.219512_f32),
            (1, -0.028999787),
            (2, -0.040731553),
            (32, -4.2057887e-5),
            (64, -4.3762673e-5),
            (96, -3.5763158e-5),
            (128, -3.4242934e-5),
            (129, 0.0),
            (130, -0.002416982),
            (160, 1.0209344e-5),
            (192, 2.4241924e-6),
            (224, -1.1522932e-6),
            (256, -1.6128339e-6),
        ] {
            let start = 176 + row * 1024;
            let value = f32::from_le_bytes(out[start..start + 4].try_into().unwrap());
            assert!(
                (value - expected).abs() <= expected.abs() * 1e-6,
                "row {row}: {value}"
            );
        }
    }

    #[test]
    fn raw_rgb_matches_tmk_hash_video() {
        // tmk-hash-video on a lossless 15 fps RGB24 NUT stream of these frames.
        let mut rgb = Vec::new();
        for t in 0..4 {
            for y in 0..64 {
                for x in 0..64 {
                    rgb.push((13 * x + 7 * y + 17 * t) as u8);
                    rgb.push(((5 * x) ^ (17 * y) ^ (t * 59)) as u8);
                    rgb.push((x * y + 19 * y + t * x) as u8);
                }
            }
        }
        let frames: Vec<_> = rgb
            .chunks_exact(64 * 64 * 3)
            .map(|pixels| Rgb {
                width: 64,
                height: 64,
                pixels,
            })
            .collect();
        let out = hash(&frames);
        let mean = [-53.33649_f32, -134.22589, 78.69721, -47.960274];
        for (chunk, expected) in out[176..192].chunks_exact(4).zip(mean) {
            assert_eq!(chunk, expected.to_le_bytes());
        }
    }

    #[test]
    fn black_frame_has_zero_energy() {
        let frame = Rgb {
            width: 64,
            height: 64,
            pixels: &[0; 64 * 64 * 3],
        };
        let out = hash(&[frame]);
        assert_eq!(&out[28..32], &1_u32.to_le_bytes());
        assert!(out[176..].iter().all(|&byte| byte == 0));
    }
}
