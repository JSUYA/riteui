pub(super) const WIDTH: i32 = 960;
pub(super) const HEIGHT: i32 = 540;

pub(super) fn format_and_top(mime: i32, w: i32, h: i32) -> Option<(u32, usize)> {
    if w != WIDTH || !(2..=HEIGHT).contains(&h) || h % 2 != 0 {
        return None;
    }
    let fourcc = match mime {
        0x22002510 => *b"IYUV", // MEDIA_FORMAT_I420
        0x22002520 => *b"NV12",
        _ => return None,
    };
    let top = (HEIGHT - h) / 2 * w * 4;
    Some((u32::from_le_bytes(fourcc), top as usize))
}

pub(super) fn layout(mime: i32, w: i32, h: i32, size: u64) -> Option<(u32, usize)> {
    let result = format_and_top(mime, w, h)?;
    if size != (w * h * 3 / 2) as u64 {
        return None;
    }
    Some(result)
}

#[test]
fn only_convert_complete_frames_that_fit_the_surface() {
    let i420 = 0x22002510;
    assert_eq!(
        layout(i420, 960, 410, 590400),
        Some((u32::from_le_bytes(*b"IYUV"), 65 * 960 * 4))
    );
    assert_eq!(
        layout(0x22002520, 960, 540, 777600),
        Some((u32::from_le_bytes(*b"NV12"), 0))
    );
    assert_eq!(layout(0, 960, 540, 777600), None);
    assert_eq!(layout(i420, 960, 540, 777599), None);
    assert_eq!(layout(i420, 960, 541, 779040), None);
    assert_eq!(layout(i420, 960, 411, 591840), None);
    assert_eq!(layout(i420, 962, 540, 779220), None);
}
