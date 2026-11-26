//! A video stage's frames: the app decodes them, the stage paces and places them.

use std::{path::Path, sync::Arc, time::Duration};

/// A decoded frame on the window's GPU: full-range 4:2:0, what Metal's surface path draws.
#[cfg(target_os = "macos")]
pub type Surface = objc2_core_foundation::CFRetained<objc2_core_video::CVPixelBuffer>;
/// No video elsewhere yet: the stage shows its base.
#[cfg(not(target_os = "macos"))]
pub type Surface = ();

pub struct Frame {
    surface: Surface,
    size: (u32, u32),
}

impl Frame {
    /// `None` for anything but full-range 4:2:0: Metal's surface path draws only that.
    ///
    /// # Safety
    /// `surface` is IOSurface-backed: a frame moves from its decoder's thread to the UI's.
    #[cfg(target_os = "macos")]
    pub unsafe fn new(surface: Surface) -> Option<Self> {
        use objc2_core_video::{
            CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
        };
        (CVPixelBufferGetPixelFormatType(&surface) == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange).then(|| {
            let size = (CVPixelBufferGetWidth(&surface) as u32, CVPixelBufferGetHeight(&surface) as u32);
            Self { surface, size }
        })
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.size
    }
}

// SAFETY: made only by `new`, whose caller vouches for IOSurface backing, a thread-safe CF object.
unsafe impl Send for Frame {}

pub trait Frames: Send {
    /// The newest frame due by `played`, if a new one is; never blocks.
    fn frame(&mut self, played: Duration) -> Option<Frame>;
    /// When the frame after the last one taken is due, zero while none is decoded yet; `None` once none will come.
    fn next_due(&self) -> Option<Duration>;
}

pub struct Video {
    pub frames: Box<dyn Frames>,
    /// A few thousand pixels of its first frame, for `accent: auto`.
    pub thumbnail: Vec<[u8; 3]>,
}

/// Opens a video file; called off the UI thread.
pub type Player = Arc<dyn Fn(&Path) -> Result<Video, String> + Send + Sync>;

/// The longest wait: a cap or a slow video still wakes this often.
const STEP: Duration = Duration::from_millis(100);
/// The most a wake counts: a longer one is a stall, not caught up.
const STALL: Duration = Duration::from_millis(250);
/// The shortest wait between frames, and the wait while the decoder has none ready.
const POLL: Duration = Duration::from_millis(8);

pub(super) struct Playing {
    frames: Box<dyn Frames>,
    played: Duration,
    /// The frame drawn, the one taken to draw next, and the newest due, held by the cap.
    shown: Option<Frame>,
    next: Option<Frame>,
    due: Option<Frame>,
    /// When the last frame was taken, on the cap's grid.
    taken: Option<Duration>,
}

impl Playing {
    pub(super) fn new(frames: Box<dyn Frames>) -> Self {
        Self { frames, played: Duration::ZERO, shown: None, next: None, due: None, taken: None }
    }

    /// Plays on by `elapsed`, and takes the frame due unless the last one taken is still to be drawn or the cap,
    /// a frame each `interval`, holds it; true for a new one. The decoder is drained either way: it decodes ahead
    /// only a few frames.
    pub(super) fn advance(&mut self, elapsed: Duration, interval: Duration) -> bool {
        self.played += elapsed.min(STALL);
        if let Some(frame) = self.frames.frame(self.played) {
            self.due = Some(frame);
        }
        if self.next.is_some() || self.opens(interval).is_some_and(|at| self.played < at) {
            return false;
        }
        self.next = self.due.take();
        if self.next.is_some() {
            // A wake a little late keeps the grid, so a cap at the video's own rate drops none; a stall, or a video
            // slower than the cap, moves it to now.
            self.taken = Some(self.opens(interval).filter(|&at| self.played < at + interval / 2).unwrap_or(self.played));
        }
        self.next.is_some()
    }

    /// `None` once the video has ended and its last frame is taken.
    pub(super) fn wait(&self, interval: Duration) -> Option<Duration> {
        // A frame held by the cap is taken when it opens; one taken and not yet drawn holds the rest.
        let held = self.opens(interval).filter(|_| self.next.is_none() && self.due.is_some());
        let at = [self.frames.next_due(), held].into_iter().flatten().min()?;
        Some(at.saturating_sub(self.played).clamp(POLL, STEP))
    }

    /// When the cap lets the next frame be taken.
    fn opens(&self, interval: Duration) -> Option<Duration> {
        self.taken.map(|taken| taken + interval)
    }

    /// The frame to draw: the last one taken.
    pub(super) fn current(&mut self) -> Option<&Frame> {
        if let Some(next) = self.next.take() {
            self.shown = Some(next);
        }
        self.shown.as_ref()
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::ptr::{NonNull, null_mut};

    use objc2_core_foundation::CFRetained;
    use objc2_core_video::{CVPixelBufferCreate, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange};

    use super::*;

    const FRAME: Duration = Duration::from_nanos(33_333_333);

    /// A 30 fps video decoded a few frames past the last one taken, as fast as they are taken.
    struct Clip(u32);

    impl Frames for Clip {
        fn frame(&mut self, played: Duration) -> Option<Frame> {
            let (queued, mut newest) = (self.0 + 3, None);
            while self.0 < queued && FRAME * self.0 <= played {
                self.0 += 1;
                newest = Some(frame());
            }
            newest
        }

        fn next_due(&self) -> Option<Duration> {
            Some(FRAME * self.0)
        }
    }

    fn frame() -> Frame {
        let mut buffer = null_mut();
        unsafe {
            let status = CVPixelBufferCreate(None, 2, 2, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, None, NonNull::from(&mut buffer));
            assert_eq!(status, 0);
            Frame::new(CFRetained::from_raw(NonNull::new(buffer).unwrap())).unwrap()
        }
    }

    /// Plays a second, every wake a millisecond late: the frames drawn, and how far the decoder trails the clock.
    fn play(fps: u32) -> (usize, Duration) {
        let (mut playing, interval) = (Playing::new(Box::new(Clip(0))), Duration::from_secs(1) / fps);
        let (mut drawn, mut at, mut elapsed) = (0, Duration::ZERO, Duration::ZERO);
        while at < Duration::from_secs(1) {
            if playing.advance(elapsed, interval) {
                drawn += 1;
                playing.current();
            }
            elapsed = playing.wait(interval).unwrap() + Duration::from_millis(1);
            at += elapsed;
        }
        (drawn, at.saturating_sub(playing.frames.next_due().unwrap()))
    }

    #[test]
    fn a_cap_draws_its_rate_and_one_at_the_video_rate_drops_none() {
        assert_eq!([1, 15, 30, 60].map(|fps| play(fps).0), [1, 15, 30, 30]);
    }

    #[test]
    fn a_low_cap_keeps_the_decoder_in_time() {
        assert!(play(1).1 < FRAME);
    }
}
