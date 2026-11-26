//! The lab's video frames: on macOS AVFoundation decodes a file on a thread of its own into full-range 4:2:0
//! IOSurfaces, a few frames ahead, looping.

use std::sync::Arc;

use crate::design::Player;

#[cfg(target_os = "macos")]
pub fn player() -> Player {
    Arc::new(mac::open)
}

#[cfg(not(target_os = "macos"))]
pub fn player() -> Player {
    Arc::new(|_| Err("no video on this platform yet".into()))
}

#[cfg(target_os = "macos")]
mod mac {
    use std::{
        path::Path,
        sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
        thread,
        time::Duration,
    };

    use objc2::{rc::autoreleasepool, runtime::AnyObject};
    use objc2_av_foundation::{AVAssetReader, AVAssetReaderStatus, AVAssetReaderTrackOutput, AVMediaTypeVideo, AVURLAsset};
    use objc2_core_video::{
        CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeightOfPlane,
        CVPixelBufferGetWidthOfPlane, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
        kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
    };
    use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

    use crate::design::{Frame, Frames, Video};

    /// Decoded frames waiting to be drawn.
    const AHEAD: usize = 3;
    /// The first frame's sample grid, for `accent: auto`.
    const GRID: usize = 32;

    struct Playback {
        frames: Receiver<(Duration, Frame)>,
        held: Option<(Duration, Frame)>,
        /// The decoder has stopped: a file it could not read on.
        ended: bool,
    }

    impl Frames for Playback {
        fn frame(&mut self, played: Duration) -> Option<Frame> {
            let mut newest = None;
            loop {
                let (at, frame) = match self.held.take().ok_or(TryRecvError::Empty).or_else(|_| self.frames.try_recv()) {
                    Ok(next) => next,
                    Err(gone) => {
                        self.ended = gone == TryRecvError::Disconnected;
                        break;
                    }
                };
                if at > played {
                    self.held = Some((at, frame));
                    break;
                }
                newest = Some(frame);
            }
            newest
        }

        fn next_due(&self) -> Option<Duration> {
            match &self.held {
                Some((at, _)) => Some(*at),
                None => (!self.ended).then_some(Duration::ZERO),
            }
        }
    }

    /// Waits for the first frame; the decoder ends when the playback is dropped.
    pub(super) fn open(path: &Path) -> Result<Video, String> {
        let path = path.to_str().ok_or("not a UTF-8 path")?.to_owned();
        let (frames, receiver) = mpsc::sync_channel(AHEAD);
        let (ready, first) = mpsc::channel();
        thread::Builder::new().name("stage video".into()).spawn(move || decode(&path, frames, ready)).map_err(|e| e.to_string())?;
        let thumbnail = first.recv().map_err(|_| "no video frame".to_string())?;
        Ok(Video { frames: Box::new(Playback { frames: receiver, held: None, ended: false }), thumbnail })
    }

    fn decode(path: &str, frames: SyncSender<(Duration, Frame)>, ready: mpsc::Sender<Vec<[u8; 3]>>) {
        let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&NSURL::fileURLWithPath(&NSString::from_str(path)), None) };
        // The async loader takes a block; this thread may wait.
        #[allow(deprecated)]
        let track = unsafe { AVMediaTypeVideo.and_then(|kind| asset.tracksWithMediaType(kind).firstObject()) };
        let Some(track) = track else { return };
        let step = Duration::from_secs_f32(1. / unsafe { track.nominalFrameRate() }.max(1.));
        // Metal's surface path draws only full range; IOSurface backing lets it map the planes.
        let format = NSNumber::new_u32(kCVPixelFormatType_420YpCbCr8BiPlanarFullRange);
        let surface = NSDictionary::<NSString, AnyObject>::new();
        let settings = NSDictionary::<NSString, AnyObject>::from_slices(
            &[&*NSString::from_str("PixelFormatType"), &*NSString::from_str("IOSurfaceProperties")],
            &[&*format as &AnyObject, &*surface as &AnyObject],
        );
        let (mut start, mut ready) = (Duration::ZERO, Some(ready));
        // A reader cannot seek: each loop is a new one.
        loop {
            let last = autoreleasepool(|_| {
                let output = unsafe { AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(&track, Some(&settings)) };
                unsafe { output.setAlwaysCopiesSampleData(false) };
                let reader = unsafe { AVAssetReader::assetReaderWithAsset_error(&asset) }.ok()?;
                unsafe { reader.addOutput(&output) };
                if !unsafe { reader.startReading() } {
                    return None;
                }
                let mut last = None;
                while let Some(sample) = unsafe { output.copyNextSampleBuffer() } {
                    let Some(buffer) = (unsafe { sample.image_buffer() }) else { continue };
                    let at = start + Duration::from_secs_f64(unsafe { sample.presentation_time_stamp().seconds() }.max(0.));
                    // SAFETY: the output settings ask for IOSurface backing.
                    let frame = unsafe { Frame::new(buffer) }?;
                    if let Some(ready) = ready.take() {
                        ready.send(thumbnail(frame.surface())).ok()?;
                    }
                    frames.send((at, frame)).ok()?;
                    last = Some(at);
                }
                // A read that failed ends here, not in a loop of what it read.
                last.filter(|_| unsafe { reader.status() } == AVAssetReaderStatus::Completed)
            });
            let Some(last) = last else { return };
            start = last + step;
        }
    }

    /// A grid of the frame's pixels as the surface shader sees them: BT.601, full range.
    fn thumbnail(buffer: &CVPixelBuffer) -> Vec<[u8; 3]> {
        if unsafe { CVPixelBufferLockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) } != 0 {
            return Vec::new();
        }
        let plane =
            |index| (CVPixelBufferGetBaseAddressOfPlane(buffer, index) as *const u8, CVPixelBufferGetBytesPerRowOfPlane(buffer, index));
        let ((luma, luma_row), (chroma, chroma_row)) = (plane(0), plane(1));
        let (w, h) = (CVPixelBufferGetWidthOfPlane(buffer, 0), CVPixelBufferGetHeightOfPlane(buffer, 0));
        let mut pixels = Vec::with_capacity(GRID * GRID);
        if !luma.is_null() && !chroma.is_null() {
            for (x, y) in (0..GRID).flat_map(|row| (0..GRID).map(move |col| (col * w / GRID, row * h / GRID))) {
                let at = y / 2 * chroma_row + x / 2 * 2;
                // SAFETY: x < w and y < h of the locked planes; the chroma plane is half of each, two bytes a sample.
                let (l, cb, cr) = unsafe { (*luma.add(y * luma_row + x), *chroma.add(at), *chroma.add(at + 1)) };
                let (l, cb, cr) = (l as f32, cb as f32 - 128., cr as f32 - 128.);
                pixels.push([l + 1.402 * cr, l - 0.3441 * cb - 0.7141 * cr, l + 1.772 * cb].map(|v| v.round().clamp(0., 255.) as u8));
            }
        }
        unsafe { CVPixelBufferUnlockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) };
        pixels
    }
}
