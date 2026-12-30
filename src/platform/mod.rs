#[cfg(target_os = "android")]
mod android;
#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(
    target_os = "android",
    target_os = "windows",
    target_vendor = "apple",
    test
))]
mod outcome;
mod unsupported;
#[cfg(any(target_arch = "wasm32", test))]
mod web;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::Arc;

use crate::backend::Backend;
use unsupported::UnsupportedBackend;

pub(crate) fn native_backend() -> Arc<dyn Backend> {
    platform_backend().unwrap_or_else(|| Arc::new(UnsupportedBackend))
}

#[cfg(target_vendor = "apple")]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    Some(Arc::new(apple::NativeBackend))
}

#[cfg(target_os = "android")]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    Some(Arc::new(android::NativeBackend))
}

#[cfg(target_os = "windows")]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    Some(Arc::new(windows::NativeBackend))
}

#[cfg(target_os = "linux")]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    Some(Arc::new(linux::NativeBackend))
}

#[cfg(target_arch = "wasm32")]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    Some(Arc::new(web::NativeBackend))
}

#[cfg(not(any(
    target_vendor = "apple",
    target_os = "android",
    target_os = "windows",
    target_os = "linux",
    target_arch = "wasm32"
)))]
fn platform_backend() -> Option<Arc<dyn Backend>> {
    None
}
