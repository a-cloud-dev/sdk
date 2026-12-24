//! What the server accepts as a preview picture.

use crate::host::{Fault, FaultKind};

const MAX_BYTES: usize = 1 << 20;
const MAX_SIDE: u32 = 4096;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG: &[u8] = &[0xff, 0xd8, 0xff];

pub(super) fn checked(bytes: &[u8]) -> Result<&[u8], Fault> {
    if bytes.len() > MAX_BYTES {
        let message = "a preview picture has at most 1 MiB";
        return Err(Fault::new(FaultKind::Limit, message));
    }
    match size(bytes) {
        Some((width, height)) if width.max(height) <= MAX_SIDE => Ok(bytes),
        _ => {
            let message = "the preview is not a PNG or JPEG picture";
            Err(Fault::new(FaultKind::Invalid, message))
        }
    }
}

fn size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(PNG) {
        let side = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        return Some((side(16)?, side(20)?));
    }
    if bytes.starts_with(JPEG) {
        return jpeg_size(bytes.get(2..)?);
    }
    None
}

fn jpeg_size(mut rest: &[u8]) -> Option<(u32, u32)> {
    loop {
        let &[0xff, marker, high, low, ..] = rest else {
            return None;
        };
        let length = usize::from(u16::from_be_bytes([high, low]));
        let is_frame = matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
        if is_frame {
            let side = |at: usize| {
                Some(u32::from(u16::from_be_bytes([
                    *rest.get(at)?,
                    *rest.get(at + 1)?,
                ])))
            };
            return Some((side(7)?, side(5)?));
        }
        rest = rest.get(2 + length..)?;
    }
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn the_sides_of_png_and_jpeg_are_read() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend([0, 0, 0, 3, 0, 0, 0, 2]);
        let jpeg = [
            0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8, 0, 2, 0, 3,
        ];

        assert_eq!(size(&png), Some((3, 2)));
        assert_eq!(size(&jpeg), Some((3, 2)));
        assert_eq!(size(b"<svg/>"), None);
    }
}
