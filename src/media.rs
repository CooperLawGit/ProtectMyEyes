use super::*;
use std::path::Path;

pub struct Image {
    raw: *mut GpImage,
    delays: Vec<u32>,
    frame: usize,
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            GdipDisposeImage(self.raw);
        }
    }
}

impl Image {
    pub unsafe fn load(path: &str) -> Option<Self> {
        if !Settings::supports(path) || !Path::new(path).is_file() {
            return None;
        }
        let mut raw = null_mut();
        if GdipLoadImageFromFile(wide(path).as_ptr(), &mut raw) != 0 {
            return None;
        }
        Some(Self {
            raw,
            delays: delays(raw),
            frame: 0,
        })
    }

    pub fn delay(&self) -> Option<u32> {
        self.delays.get(self.frame).copied()
    }

    pub fn advance(&mut self) -> Option<u32> {
        self.delay()?;
        self.frame = (self.frame + 1) % self.delays.len();
        unsafe {
            if GdipImageSelectActiveFrame(self.raw, &FrameDimensionTime, self.frame as u32) != 0 {
                return None;
            }
        }
        self.delay()
    }

    pub unsafe fn draw(&self, g: *mut GpGraphics, width: i32, height: i32) {
        if self.delay().is_some() {
            GdipSetInterpolationMode(g, InterpolationModeNearestNeighbor);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        }
        GdipDrawImageRectI(g, self.raw, 0, 0, width, height);
        let mut shade = null_mut();
        if GdipCreateSolidFill(0xab08182a, &mut shade) == 0 {
            GdipFillRectangleI(g, shade.cast(), 0, 0, width, height);
            GdipDeleteBrush(shade.cast());
        }
    }
}

// GDI+ stores one delay in hundredths of a second per animated GIF frame.
unsafe fn delays(image: *mut GpImage) -> Vec<u32> {
    let mut count = 0;
    let mut size = 0;
    if GdipImageGetFrameCount(image, &FrameDimensionTime, &mut count) != 0
        || !(2..=65535).contains(&count)
        || GdipGetPropertyItemSize(image, PropertyTagFrameDelay, &mut size) != 0
        || size as usize != size_of::<PropertyItem>() + count as usize * 4
    {
        return vec![];
    }
    let mut storage = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
    let item = storage.as_mut_ptr().cast::<PropertyItem>();
    if GdipGetPropertyItem(image, PropertyTagFrameDelay, size, item) != 0
        || (*item).r#type as u32 != PropertyTagTypeLong
        || (*item).length != count * 4
        || (*item).value != item.add(1).cast()
    {
        return vec![];
    }
    std::slice::from_raw_parts((*item).value.cast::<u32>(), count as usize)
        .iter()
        .map(|delay| delay.saturating_mul(10).clamp(20, USER_TIMER_MAXIMUM))
        .collect()
}

#[test]
fn gif_follows_frame_delays_and_loops() {
    unsafe {
        let mut token = 0;
        let mut input: GdiplusStartupInput = zeroed();
        input.GdiplusVersion = 1;
        assert_eq!(GdiplusStartup(&mut token, &input, null_mut()), 0);
        let mut image = Image::load("tests/two-frames.gif").unwrap();
        for (delay, color) in [(90, 0xff087f80), (170, 0xffa5f2a3), (90, 0xff087f80)] {
            assert_eq!(image.delay(), Some(delay));
            let mut pixel = 0;
            assert_eq!(GdipBitmapGetPixel(image.raw.cast(), 0, 0, &mut pixel), 0);
            assert_eq!(pixel, color);
            image.advance();
        }
        drop(image);
        assert_eq!(
            Image::load("assets/ProtectMyEyes.png").unwrap().delay(),
            None
        );
        assert!(Image::load("tests/missing.gif").is_none());
        GdiplusShutdown(token);
    }
}
