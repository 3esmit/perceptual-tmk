#![doc = include_str!("../README.md")]
//! TMK+PDQF video fingerprints.
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// Hash 64 × 64 RGB8 frames in display order at 15 fps. Pass an empty
/// `thumbnails` slice. Returns the raw little-endian TMK1 file bytes.
///
/// Supply 1 to 16,384 frames. Invalid frame data or thumbnails return an error.
pub fn hash(frames: &[Rgb<'_>], thumbnails: &[u8]) -> Result<Vec<u8>, &'static str> {
    if frames.is_empty() {
        return Err("expected at least one video frame");
    }
    if frames.len() > 16384 {
        return Err("too many video frames");
    }
    if !thumbnails.is_empty() {
        return Err("invalid keyframe thumbnails");
    }
    for frame in frames {
        if frame.width != 64
            || frame.height != 64
            || frame.pixels.len() != frame.width * frame.height * 3
        {
            return Err("invalid video frame");
        }
    }
    Ok(algorithm::hash(frames))
}

#[test]
fn rejects_empty_and_malformed_frames() {
    assert_eq!(hash(&[], &[]), Err("expected at least one video frame"));
    let bad = Rgb {
        width: usize::MAX,
        height: 64,
        pixels: &[],
    };
    assert_eq!(hash(&[bad], &[]), Err("invalid video frame"));
}

#[test]
fn requires_64_pixel_frames() {
    let frame = Rgb {
        width: 32,
        height: 32,
        pixels: &[0; 32 * 32 * 3],
    };
    assert_eq!(hash(&[frame], &[]), Err("invalid video frame"));
    let frame = Rgb {
        width: 64,
        height: 64,
        pixels: &[0; 64 * 64 * 3],
    };
    let bytes = hash(&[frame], &[]).unwrap();
    assert_eq!(&bytes[..12], b"TMK1FVECPDQF");
}
