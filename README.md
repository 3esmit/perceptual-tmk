# perceptual-tmk

TMK+PDQF video fingerprinting in Rust with binary TMK1 feature vectors.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-tmk.git perceptual-tmk
```

```rust
use perceptual_tmk::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_tmk::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at 15 frames per second. Use packed row-major 64×64 RGB8, with 12,288 bytes per frame. Pass `&[]` for `thumbnails`.

The `Vec<u8>` holds a 263,344-byte little-endian TMK1 file starting with `TMK1FVECPDQF`. Save the bytes directly for comparison with `tmk-two-level-score`.

The first level averages the 256 raw PDQF coefficients per frame. The second level projects normalized frame features onto sine and cosine functions across four periods. Frame order affects this level.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
