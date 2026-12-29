# tmk

Version 0.1.0

TMK+PDQF video fingerprinting in Rust with binary TMK1 feature vectors.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ThreatExchange | **86.82%** | 2.89×–8.31× | 4/4 | 4/4 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-tmk.git --branch main tmk
```

```rust
use tmk::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = tmk::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at 15 frames per second. Use packed row-major 64×64 RGB8, with 12,288 bytes per frame. Pass `&[]` for `thumbnails`.

The `Vec<u8>` holds a 263,344-byte little-endian TMK1 file starting with `TMK1FVECPDQF`. Save the bytes directly for comparison with `tmk-two-level-score`.

The first level averages the 256 raw PDQF coefficients per frame. The second level projects normalized frame features onto sine and cosine functions across four periods. Frame order affects this level.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ThreatExchange

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 4×64×64 noise | **86.20% less** | 7.25× | 630.587 | 4,569.823 |
| 41×64×64 pattern | **87.96% less** | 8.31× | 3,721.779 | 30,920.628 |
| 120×64×64 noise | **65.42% less** | 2.89× | 15,288.06 | 44,207.804 |
| 301×64×64 pattern | **87.44% less** | 7.96× | 22,006.585 | 175,151.918 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 4×64×64 noise | 1812.9 | 7210.7 | 1585.8 |
| 41×64×64 pattern | 7078.9 | 46,403 | 268.7 |
| 120×64×64 noise | 23,421 | 84,498 | 65.41 |
| 301×64×64 pattern | 66,403 | 200,573 | 45.44 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 1056.5 | 4749.6 | 2.84 | 3.08 | 1.73 | 7.97 |
| 41×64×64 pattern | 2770.8 | 32,607 | 3.15 | 3.51 | 2.10 | 8.42 |
| 120×64×64 noise | 10,440 | 45,915 | 4.08 | 4.44 | 3.03 | 9.92 |
| 301×64×64 pattern | 20,817 | 163,259 | 6.22 | 6.57 | 5.17 | 11.93 |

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
| 4×64×64 noise | 746.7 | 74.34 | 747.0 | 309.5 | 99.66% | 79 | 7584 | 4 |
| 41×64×64 pattern | 4446.3 | 129.1 | 2370.4 | 400.4 | 100.01% | 13 | 1261 | 0 |
| 120×64×64 noise | 34,195 | 91.98 | 10,440 | 0 | 99.47% | 7 | 672 | 2 |
| 301×64×64 pattern | 40,546 | 160.3 | 20,817 | 0 | 99.69% | 7 | 672 | 5 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 1.79 | 2.50 | 1.70 | 132 | 0 |
| 41×64×64 pattern | 2.41 | 2.88 | 2.08 | 132 | 0 |
| 120×64×64 noise | 3.27 | 3.80 | 3.00 | 132 | 0 |
| 301×64×64 pattern | 5.40 | 5.94 | 5.14 | 132 | 0 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Rust timings use the shared libraries from release/0.1. The reference measurements come from a separate run on the same inputs. CPU load can differ between runs.

Sizes list frame count, width and height. The clips run at 15 fps. The comparison covers all 263,344 serialized bytes per signature.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust updates both levels as each frame arrives, keeping the size of the pooling buffers independent of clip length. The zero-frequency cosine bin uses a direct sum and its sine bin stays zero. For the other bins, each product and addition uses double precision before rounding back to single precision after each frame, matching ThreatExchange’s accumulation order.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [ThreatExchange reference source](https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-tmk/blob/main/LICENSE).
