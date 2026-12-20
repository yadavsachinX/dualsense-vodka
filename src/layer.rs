//! The layer's own DualSense reports (motors, adaptive triggers, light bar), seen on their way to the pad through
//! the `WriteFile` its executable imports.
//!
//! A DualSense either rumbles (a report with the vibration-emulation bits) or plays haptics (an all-zero report puts
//! it back), never both: rumble mode mutes the haptics and the speaker. So while haptics stream to a pad, the pad is
//! never let into rumble mode. Every layer report goes out without those bits and without motors, and the motors
//! are played in the haptics instead ([`motors`]), as the PS5 mixes rumble into them. Trigger effects pass through.
//! Active lighting and speaker settings take priority over conflicting layer updates.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use windows_sys::Win32::Devices::HumanInterfaceDevice::{HIDD_ATTRIBUTES, HidD_GetAttributes};
use windows_sys::Win32::Foundation::{ERROR_IO_PENDING, GetLastError, HANDLE};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::core::BOOL;

use crate::output::{self, flags_at};
#[cfg(test)]
use crate::reports::crc32;
use crate::{haptics, hook, pad};

type WriteFileFn = unsafe extern "system" fn(HANDLE, *const u8, u32, *mut u32, *mut OVERLAPPED) -> BOOL;

static REAL: AtomicUsize = AtomicUsize::new(0);
// Keep different transports independent even when both are connected.
static MOTORS: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];

pub fn disconnected(bluetooth: bool) {
    MOTORS[bluetooth as usize].store(0, Ordering::Release);
}

pub fn motors() -> (f32, f32) {
    let m = MOTORS[haptics::streaming_on(true) as usize].load(Ordering::Acquire);
    (f32::from((m >> 8) as u8) / 255.0, f32::from(m as u8) / 255.0)
}

pub fn quiet(report: &[u8]) -> Option<Vec<u8>> {
    output::merge(report, true, false, Default::default())
}

fn is_dualsense(handle: HANDLE) -> bool {
    // SAFETY: plain data.
    let mut a: HIDD_ATTRIBUTES = unsafe { std::mem::zeroed() };
    a.Size = size_of::<HIDD_ATTRIBUTES>() as u32;
    // SAFETY: a handle the layer is writing to; a handle that is no HID device fails.
    unsafe { HidD_GetAttributes(handle, &mut a) && a.VendorID == 0x054C && matches!(a.ProductID, 0x0CE6 | 0x0DF2) }
}

unsafe extern "system" fn write_file(h: HANDLE, buf: *const u8, len: u32, written: *mut u32, ov: *mut OVERLAPPED) -> BOOL {
    // SAFETY: set before this was placed.
    let real: WriteFileFn = unsafe { std::mem::transmute(REAL.load(Ordering::Acquire)) };
    if !buf.is_null() && len >= 48 {
        // SAFETY: the caller's buffer of `len` bytes.
        let report = unsafe { std::slice::from_raw_parts(buf, len as usize) };
        if let Some((at, bluetooth)) = flags_at(report)
            && is_dualsense(h)
        {
            crate::trigger::observe(bluetooth, &report[at..]);
            let streaming = haptics::streaming_on(bluetooth);
            let request = output::request(&report[at..]);
            if let Some(m) = request {
                MOTORS[bluetooth as usize].store(m, Ordering::Release);
            }
            if haptics::LOG_BURSTS.load(Ordering::Relaxed) {
                crate::log!(
                    "layer report: flags {:02x} {:02x}, motors {:?}, streaming {}",
                    report[at], report[at + 1], request.map(|m| ((m >> 8) as u8, m as u8)), streaming
                );
            }
            let out = output::merge(report, streaming, streaming && pad::speaker_active(), crate::lights::current());
            if let Some(q) = out {
                // SAFETY: the caller's arguments, with our buffer.
                return unsafe { write_now(real, h, &q, written, ov) };
            }
        }
    }
    // SAFETY: the caller's arguments as they came.
    unsafe { real(h, buf, len, written, ov) }
}

/// Writes `r`, which is gone when this returns, so an overlapped write is waited for (at most 100 ms) first.
unsafe fn write_now(real: WriteFileFn, h: HANDLE, r: &[u8], written: *mut u32, ov: *mut OVERLAPPED) -> BOOL {
    // SAFETY: the caller's handle and overlapped, our buffer.
    unsafe {
        let ok = real(h, r.as_ptr(), r.len() as u32, written, ov);
        if ok != 0 || ov.is_null() || GetLastError() != ERROR_IO_PENDING {
            return ok;
        }
        let mut n = 0;
        if GetOverlappedResultEx(h, ov, &mut n, 100, 0) != 0 {
            if !written.is_null() {
                *written = n;
            }
            return 1;
        }
        CancelIoEx(h, ov);
        GetOverlappedResult(h, ov, &mut n, 1);
        0
    }
}

/// Restore only the current motor request on the link that stopped playing.
pub fn stream_ended(bluetooth: bool) {
    let m = MOTORS[bluetooth as usize].load(Ordering::Acquire);
    if let Some(r) = output::restore(bluetooth, m) {
        pad::send_raw(bluetooth, &r);
    }
}

/// Puts [`write_file`] in the game process's main module's import of `WriteFile` (the layer's executable).
pub fn install() -> hook::Result {
    // SAFETY: the main module is mapped; the PE headers and import table are read as Windows laid them out.
    unsafe {
        let exe = GetModuleHandleW(std::ptr::null()) as usize;
        let nt = exe + *((exe + 0x3C) as *const u32) as usize;
        // PE32+: the data directories start 112 bytes into the optional header; imports are the second.
        let imports = *((nt + 24 + 112 + 8) as *const u32) as usize;
        if imports == 0 {
            return Err("the layer imports nothing".into());
        }
        let mut desc = exe + imports;
        loop {
            let (names, slots) = (*(desc as *const u32) as usize, *((desc + 16) as *const u32) as usize);
            if names == 0 && slots == 0 {
                return Err("the layer does not import WriteFile".into());
            }
            let names = exe + if names != 0 { names } else { slots };
            for i in 0.. {
                let thunk = *((names + i * 8) as *const u64);
                if thunk == 0 {
                    break;
                }
                if thunk >> 63 != 0 {
                    continue;
                }
                let name = std::ffi::CStr::from_ptr((exe + thunk as u32 as usize + 2) as *const _);
                if name.to_bytes() == b"WriteFile" {
                    return place(exe + slots + i * 8);
                }
            }
            desc += 20;
        }
    }
}

/// The import slot is read-only once Windows filled it: made writable for the one store, then put back.
unsafe fn place(slot: usize) -> hook::Result {
    // SAFETY: a slot of the main module's import table.
    unsafe {
        let mut was = 0;
        if VirtualProtect(slot as *const _, 8, PAGE_READWRITE, &mut was) == 0 {
            return Err(format!("{slot:#x} could not be made writable ({})", GetLastError()));
        }
        let cell = &*(slot as *const AtomicUsize);
        REAL.store(cell.load(Ordering::Acquire), Ordering::Release);
        cell.store(write_file as WriteFileFn as usize, Ordering::Release);
        VirtualProtect(slot as *const _, 8, was, &mut was);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_clears_only_the_vibration_bits_and_motors() {
        let mut usb = vec![0u8; 48];
        usb[..5].copy_from_slice(&[0x02, 0x03 | 0x04 | 0x08, 0x15, 0x80, 0xFF]);
        usb[11] = 0x21; // a right-trigger effect
        let q = quiet(&usb).unwrap();
        assert_eq!(&q[..5], &[0x02, 0x0C, 0x15, 0, 0]);
        assert_eq!(q[11], 0x21);

        let mut bt = vec![0u8; 78];
        bt[..7].copy_from_slice(&[0x31, 0, 0x10, 0x07, 0x04, 0x40, 0x40]);
        let q = quiet(&bt).unwrap();
        assert_eq!(&q[3..7], &[0x04, 0x04, 0, 0]);
        assert_eq!(q[74..78], crc32(&[&[0xA2], &q[..74]]).to_le_bytes());
        assert!(quiet(&[0x05; 48]).is_none());
    }

    #[test]
    fn the_write_file_slot_is_replaced_in_a_read_only_page() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READONLY, VirtualAlloc};
        // SAFETY: a page of ours.
        unsafe {
            let page = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) as usize;
            *(page as *mut usize) = 0x1234;
            let mut was = 0;
            VirtualProtect(page as *const _, 4096, PAGE_READONLY, &mut was);
            place(page).unwrap();
            assert_eq!(*(page as *const usize), write_file as WriteFileFn as usize);
            assert_eq!(REAL.load(Ordering::Relaxed), 0x1234);
        }
    }
}
