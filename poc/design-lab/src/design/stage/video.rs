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

/// A stall is not caught up: the video goes on from where it stopped.
pub(super) const STEP: Duration = Duration::from_millis(100);
/// The shortest wait between frames, and the wait while the decoder has none ready.
const POLL: Duration = Duration::from_millis(8);

pub(super) struct Playing {
    frames: Box<dyn Frames>,
    played: Duration,
    /// The frame drawn, and the one taken to draw next.
    shown: Option<Frame>,
    next: Option<Frame>,
}

impl Playing {
    pub(super) fn new(frames: Box<dyn Frames>) -> Self {
        Self { frames, played: Duration::ZERO, shown: None, next: None }
    }

    /// Plays on by `elapsed` and takes the frame due, unless the last one taken is still to be drawn; true for a new one.
    pub(super) fn advance(&mut self, elapsed: Duration) -> bool {
        if self.next.is_some() {
            return false;
        }
        self.played += elapsed;
        self.next = self.frames.frame(self.played);
        self.next.is_some()
    }

    /// `None` once the video has ended. A wait is one `STEP` at most: a longer one would be counted as a stall.
    pub(super) fn wait(&self) -> Option<Duration> {
        self.frames.next_due().map(|due| due.saturating_sub(self.played).clamp(POLL, STEP))
    }

    /// The frame to draw: the last one taken.
    pub(super) fn current(&mut self) -> Option<&Frame> {
        if let Some(next) = self.next.take() {
            self.shown = Some(next);
        }
        self.shown.as_ref()
    }
}
