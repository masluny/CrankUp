//! The microphone permission (macOS asks before any app reads an audio input). Monitoring checks
//! it first, as the Swift app does, so a refusal can say where to allow it.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

/// Off macOS nothing asks, so only `Authorized` is made there.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Status {
    Authorized,
    NotDetermined,
    Denied,
}

/// An answer to `request` that `poll` has not taken yet: 0 none, 1 granted, 2 refused.
#[derive(Clone, Default)]
pub struct Pending(Arc<AtomicI32>);

impl Pending {
    pub fn take(&self) -> Option<bool> {
        match self.0.swap(0, Ordering::AcqRel) {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2::msg_send;

    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {
        static AVMediaTypeAudio: *const AnyObject;
    }

    fn device() -> Option<&'static AnyClass> { AnyClass::get("AVCaptureDevice") }

    pub fn status() -> Status {
        let Some(class) = device() else { return Status::Authorized };
        let value: isize = unsafe { msg_send![class, authorizationStatusForMediaType: AVMediaTypeAudio] };
        match value {
            3 => Status::Authorized,
            0 => Status::NotDetermined,
            _ => Status::Denied,
        }
    }

    pub fn request(pending: &Pending, waker: Option<rune::Waker>) {
        let Some(class) = device() else { return };
        let slot = pending.0.clone();
        let block = block2::RcBlock::new(move |granted: Bool| {
            slot.store(if granted.as_bool() { 1 } else { 2 }, Ordering::Release);
            if let Some(w) = &waker { w(); }
        });
        unsafe {
            let _: () = msg_send![class, requestAccessForMediaType: AVMediaTypeAudio, completionHandler: &*block];
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;
    pub fn status() -> Status { Status::Authorized }
    pub fn request(_: &Pending, _: Option<rune::Waker>) {}
}

pub use imp::{request, status};
