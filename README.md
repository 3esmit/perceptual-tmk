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

## Implementation notes

Rust updates both levels as each frame arrives, keeping the size of the pooling buffers independent of clip length. The zero-frequency cosine bin uses a direct sum and its sine bin stays zero. For the other bins, each product and addition uses double precision before rounding back to single precision after each frame, matching ThreatExchange’s accumulation order.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Sizes list frame count, width and height. The clips run at 15 fps. The comparison covers all 263,344 serialized bytes per signature.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ThreatExchange 6f969578

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 547.8 | 768.7 | 1142.9 | 4569.8 | 7210.7 | 5.945× | 1301.0 |
| 41×64×64 pattern | 2891.3 | 4024.0 | 5258.7 | 30,921 | 46,403 | 7.684× | 248.5 |
| 120×64×64 noise | 6981.3 | 11,817 | 17,732 | 44,208 | 84,498 | 3.741× | 84.62 |
| 301×64×64 pattern | 17,265 | 30,366 | 41,348 | 175,152 | 200,573 | 5.768× | 32.93 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 784.2 | 4749.6 | 2.63 | 3.08 | 1.55 | 8.03 |
| 41×64×64 pattern | 4276.8 | 32,607 | 3.20 | 3.51 | 2.11 | 8.48 |
| 120×64×64 noise | 11,959 | 45,915 | 4.00 | 4.44 | 2.92 | 9.98 |
| 301×64×64 pattern | 30,753 | 163,259 | 6.13 | 6.57 | 5.05 | 11.99 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 49,152 | 525,488 | 525,488 | 3 / 0 | 525,488 | 263,344 |
| 41×64×64 pattern | 503,808 | 525,488 | 525,488 | 3 / 0 | 525,488 | 263,344 |
| 120×64×64 noise | 1,474,560 | 525,488 | 525,488 | 3 / 0 | 525,488 | 263,344 |
| 301×64×64 pattern | 3,698,688 | 525,488 | 525,488 | 3 / 0 | 525,488 | 263,344 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 1100.3 | 60.98 | 667.8 | 116.4 | 100.01% | 65 | 6240 | 0 |
| 41×64×64 pattern | 4504.6 | 119.4 | 4275.9 | 0.833 | 100.01% | 12 | 1164 | 0 |
| 120×64×64 noise | 15,880 | 119.0 | 11,294 | 665.0 | 100.00% | 7 | 672 | 0 |
| 301×64×64 pattern | 31,378 | 116.2 | 30,740 | 13.29 | 99.33% | 7 | 672 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 1.85 | 2.30 | 1.50 | 132 | 0 |
| 41×64×64 pattern | 2.41 | 2.86 | 2.07 | 132 | 0 |
| 120×64×64 noise | 3.27 | 3.66 | 2.87 | 132 | 0 |
| 301×64×64 pattern | 5.39 | 5.80 | 5.00 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 41×64×64 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 120×64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 301×64×64 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 41×64×64 | tmkpy 0.1.1 C++ | 5950.9 | 12,197 | same output |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-tmk/blob/31f79a4a6d22d48c4e78fc22f10509fc1ea5ecf5/LICENSE).
