//! Event-driven WASAPI output. Only commands cross threads, keeping device interfaces on the COM worker.

use crate::audio::{Command, Mixer};
use std::{
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::null,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::Win32::{
    Media::{Audio::*, KernelStreaming::*, Multimedia::*},
    System::Com::*,
};
use windows_sys::Win32::{Foundation::*, System::Threading::*};

/// One startup event and a queue shared by the session and audio worker.
struct Shared {
    commands: Mutex<Vec<Command>>,
    ready: OwnedHandle,
    stopped: AtomicBool,
}
impl Shared {
    /// Wait for either a running client or an early worker exit.
    fn wait_for_start(&self) -> bool {
        // SAFETY: Shared owns the event for the entire wait.
        unsafe {
            WaitForSingleObject(self.ready.as_raw_handle(), INFINITE);
        }
        !self.stopped.load(Ordering::Acquire)
    }

    /// Release a startup waiter on either outcome.
    fn notify(&self) {
        // SAFETY: The event stays open while this Shared reference exists.
        unsafe {
            SetEvent(self.ready.as_raw_handle());
        }
    }

    /// Publish termination before waking a potentially blocked creator.
    fn worker_exited(&self) {
        self.stopped.store(true, Ordering::Release);
        self.notify();
    }
}

/// Joins the worker on drop, including failed startup.
pub struct Playback {
    shared: Arc<Shared>,
    thread: OwnedHandle,
}

/// Create an initially unsignalled auto-reset event.
fn event() -> Option<OwnedHandle> {
    // SAFETY: Null parameters select defaults. Only adopt a non-null, newly created event.
    unsafe {
        let handle = CreateEventW(null(), 0, 0, null());
        if handle.is_null() {
            None
        } else {
            Some(OwnedHandle::from_raw_handle(handle))
        }
    }
}

impl Playback {
    /// Return None if the thread or default endpoint cannot start.
    pub fn start() -> Option<Self> {
        let shared = Arc::new(Shared {
            commands: Mutex::new(Vec::new()),
            ready: event()?,
            stopped: AtomicBool::new(false),
        });
        // Transfer exactly one strong reference to the worker. If creation
        // fails no callback can run, so the caller must reclaim it.
        let worker = Arc::into_raw(shared.clone());
        // SAFETY: The callback consumes the raw Arc once on success. Only failure reclaims it here.
        let thread = unsafe {
            let handle = CreateThread(
                null(),
                0,
                Some(audio_worker),
                worker.cast(),
                0,
                std::ptr::null_mut(),
            );
            if handle.is_null() {
                drop(Arc::from_raw(worker));
                return None;
            }
            OwnedHandle::from_raw_handle(handle)
        };
        let playback = Self { shared, thread };
        playback.shared.wait_for_start().then_some(playback)
    }

    /// Move queued commands to a live worker in submission order.
    pub fn submit(&self, commands: &mut Vec<Command>) {
        if !commands.is_empty() && !self.shared.stopped.load(Ordering::Acquire) {
            self.shared.commands.lock().unwrap().append(commands);
        }
    }
}
impl Drop for Playback {
    /// Request shutdown and wait before releasing the thread handle.
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        // SAFETY: Playback still owns the worker handle while joining from the session thread.
        unsafe {
            WaitForSingleObject(self.thread.as_raw_handle(), INFINITE);
        }
    }
}

/// # Safety
/// Pass one unclaimed Arc::into_raw reference to Shared on a new OS thread.
unsafe extern "system" fn audio_worker(context: *mut std::ffi::c_void) -> u32 {
    // The worker owns the reference passed by Playback::start. All WASAPI
    // interfaces are created and released on this COM apartment.
    // SAFETY: CreateThread supplies the transferred Arc. Balance successful COM setup on this thread.
    unsafe {
        let worker = Arc::from_raw(context.cast::<Shared>());
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
            play(&worker);
            CoUninitialize();
        }
        worker.worker_exited();
    }
    0
}

type Render = unsafe fn(*mut u8, usize, usize, &mut Mixer);
/// # Safety
/// Provide exclusive writable storage for frames * channels samples of T without overflow.
unsafe fn render<T: dasp_sample::FromSample<f32> + Copy>(
    ptr: *mut u8,
    frames: usize,
    channels: usize,
    mixer: &mut Mixer,
) {
    // The format check below guarantees exactly channels * sizeof(T) bytes
    // per frame. The buffer is exclusively ours until ReleaseBuffer.
    for frame in 0..frames {
        let sample = T::from_sample_(mixer.sample());
        for channel in 0..channels {
            // SAFETY: The loop bounds stay within the supplied sample count. Device alignment is immaterial.
            unsafe {
                ptr.cast::<T>()
                    .add(frame * channels + channel)
                    .write_unaligned(sample);
            }
        }
    }
}

// GetMixFormat returns a complete WAVEFORMATEXTENSIBLE when the tag
// indicates it. Keep the original pointer for access beyond the base header.
/// # Safety
/// Supply a readable base header and any extension indicated by its tag and size.
unsafe fn format(mix: *const WAVEFORMATEX) -> Option<Render> {
    // SAFETY: The caller keeps the complete format allocation alive during inspection.
    let f = unsafe { &*mix };
    let bits = f.wBitsPerSample;
    if f.nChannels == 0
        || f.nSamplesPerSec == 0
        || f.nSamplesPerSec > crate::chip::CLOCK_HZ
        || u32::from(f.nBlockAlign) * 8 != u32::from(f.nChannels) * u32::from(bits)
    {
        return None;
    }
    let float = match u32::from(f.wFormatTag) {
        WAVE_FORMAT_PCM => false,
        WAVE_FORMAT_IEEE_FLOAT => true,
        WAVE_FORMAT_EXTENSIBLE if f.cbSize >= 22 => {
            // SAFETY: The extensible tag and at least 22 extra bytes cover SubFormat.
            let sub = unsafe { (*mix.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat };
            if sub == KSDATAFORMAT_SUBTYPE_PCM {
                false
            } else if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT {
                true
            } else {
                return None;
            }
        }
        _ => return None,
    };
    Some(match (float, bits) {
        (true, 32) => render::<f32>,
        (false, 8) => render::<u8>,
        (false, 16) => render::<i16>,
        (false, 32) => render::<i32>,
        (false, 64) => render::<i64>,
        _ => return None,
    })
}

/// Validated device geometry and its matching interleaved sample writer.
struct DeviceFormat {
    rate: u32,
    channels: usize,
    render: Render,
}

/// Negotiate shared mode, retaining no pointers into the COM format allocation.
fn initialize(client: &IAudioClient) -> Option<DeviceFormat> {
    // SAFETY: GetMixFormat supplies the full COM allocation. Initialize borrows it before the single free.
    unsafe {
        let mix = client.GetMixFormat().ok()?;
        let rate = (*mix).nSamplesPerSec;
        let channels = (*mix).nChannels as usize;
        let render = format(mix);
        let init = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
            0,
            0,
            mix,
            None,
        );
        CoTaskMemFree(Some(mix.cast()));
        init.ok()?;
        Some(DeviceFormat {
            rate,
            channels,
            render: render?,
        })
    }
}

/// Fill only unused frames on each device notification, ending on stop or device error.
fn play(shared: &Shared) -> Option<()> {
    // SAFETY: COM is initialised on this worker and interfaces stay here. The event outlives the client.
    // GetBuffer grants exclusive frames in the negotiated format until ReleaseBuffer.
    unsafe {
        let available = event()?;
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None).ok()?;
        let DeviceFormat {
            rate,
            channels,
            render,
        } = initialize(&client)?;
        let capacity = client.GetBufferSize().ok()?;
        client
            .SetEventHandle(windows::Win32::Foundation::HANDLE(
                available.as_raw_handle() as isize,
            ))
            .ok()?;
        let output: IAudioRenderClient = client.GetService().ok()?;
        let mut mixer = Mixer::new(rate);
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        client.Start().ok()?;
        shared.notify();
        while !shared.stopped.load(Ordering::Acquire) {
            match WaitForSingleObject(available.as_raw_handle(), 100) {
                WAIT_TIMEOUT => continue,
                WAIT_OBJECT_0 => {}
                _ => break,
            }
            let frames = capacity.checked_sub(client.GetCurrentPadding().ok()?)?;
            if frames == 0 {
                continue;
            }
            let buffer = output.GetBuffer(frames).ok()?;
            for command in shared.commands.lock().unwrap().drain(..) {
                mixer.command(command, frames as usize);
            }
            render(buffer, frames as usize, channels, &mut mixer);
            output.ReleaseBuffer(frames, 0).ok()?;
        }
        client.Stop().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_buffers_match_mixer() {
        for (tag, bits) in [
            (WAVE_FORMAT_IEEE_FLOAT, 32),
            (WAVE_FORMAT_PCM, 8),
            (WAVE_FORMAT_PCM, 16),
            (WAVE_FORMAT_PCM, 32),
            (WAVE_FORMAT_PCM, 64),
        ] {
            for (rate, channels) in [(44100, 1), (48000, 2), (96000, 6)] {
                let f = WAVEFORMATEX {
                    wFormatTag: tag as u16,
                    nChannels: channels as u16,
                    nSamplesPerSec: rate,
                    nBlockAlign: (bits / 8 * channels) as u16,
                    wBitsPerSample: bits as u16,
                    ..Default::default()
                };
                // SAFETY: Both test tags describe base headers with no extension.
                let render = unsafe { format(&f) }.unwrap();
                let (mut actual, mut reference) = (Mixer::new(rate), Mixer::new(rate));
                let frames = rate as usize / 100;
                let mut bytes = vec![0u8; frames * channels * bits / 8];
                let mut audible = false;
                for _ in 0..90 {
                    // SAFETY: bytes uniquely owns the exact interleaved size for the selected renderer.
                    unsafe {
                        render(bytes.as_mut_ptr(), frames, channels, &mut actual);
                    }
                    for frame in bytes.chunks_exact(channels * bits / 8) {
                        let v = reference.sample();
                        audible |= v != 0.0;
                        use dasp_sample::FromSample;
                        for sample in frame.chunks_exact(bits / 8) {
                            match (tag, bits) {
                                (WAVE_FORMAT_IEEE_FLOAT, 32) => assert_eq!(sample, v.to_le_bytes()),
                                (_, 8) => assert_eq!(sample, u8::from_sample_(v).to_le_bytes()),
                                (_, 16) => assert_eq!(sample, i16::from_sample_(v).to_le_bytes()),
                                (_, 32) => assert_eq!(sample, i32::from_sample_(v).to_le_bytes()),
                                (_, 64) => assert_eq!(sample, i64::from_sample_(v).to_le_bytes()),
                                _ => unreachable!(),
                            }
                        }
                    }
                }
                assert!(audible);
            }
        }
    }
}
