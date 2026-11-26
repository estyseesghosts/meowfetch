//! Windows native collectors and console mode handling. FFI is confined here.

use std::ffi::c_void;
use std::io;
use std::io::{StdoutLock, Write};
use std::mem;
use std::os::windows::io::AsRawHandle;

use crate::report;
use crate::report::Color;
use crate::snapshot;
use crate::snapshot::{Memory, Snapshot};

const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

// Exact layouts of MEMORYSTATUSEX and RTL_OSVERSIONINFOW in the Windows SDK.
#[repr(C)]
struct MemoryStatus {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[repr(C)]
struct VersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform_id: u32,
    service_pack: [u16; 128],
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
    fn GetTickCount64() -> u64;
    fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
    fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(info: *mut VersionInfo) -> i32;
}

pub(crate) fn collect() -> Snapshot {
    Snapshot {
        user: snapshot::environment("USERNAME"),
        host: snapshot::environment("COMPUTERNAME"),
        os: "Windows".to_owned(),
        kernel: kernel_version(),
        // SAFETY: GetTickCount64 takes no arguments and has no caller obligations.
        uptime_seconds: Some(unsafe { GetTickCount64() } / 1_000),
        memory: physical_memory(),
        shell: None,
        desktop: None,
    }
}

fn kernel_version() -> Option<String> {
    let mut info = VersionInfo {
        size: mem::size_of::<VersionInfo>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform_id: 0,
        service_pack: [0; 128],
    };
    // SAFETY: info is a writable, correctly aligned SDK-layout structure with
    // the required size field. The synchronous call does not retain its pointer.
    if unsafe { RtlGetVersion(&mut info) } != 0 {
        return None;
    }
    Some(format!("{}.{}.{}", info.major, info.minor, info.build))
}

fn physical_memory() -> Option<Memory> {
    let mut status = MemoryStatus {
        length: mem::size_of::<MemoryStatus>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // SAFETY: status is a writable, aligned MEMORYSTATUSEX with its size set.
    // The synchronous call does not retain the pointer.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return None;
    }
    Memory::new(status.total_phys, status.avail_phys)
}

pub(crate) fn write_report(
    stdout: &mut StdoutLock<'_>,
    snapshot: &Snapshot,
    allow_color: bool,
) -> io::Result<()> {
    let handle = stdout.as_raw_handle();
    let mut original_mode = 0;
    let mut changed_mode = false;
    let mut use_color = false;
    // SAFETY: handle belongs to the live stdout lock and original_mode is
    // a valid writable DWORD. Invalid console handles are reported as failure.
    if allow_color
        && !handle.is_null()
        && unsafe { GetConsoleMode(handle, &mut original_mode) } != 0
    {
        let requested_mode =
            original_mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        if original_mode == requested_mode {
            use_color = true;
        } else {
            // SAFETY: handle is still live; mode preserves the existing bits.
            changed_mode = unsafe { SetConsoleMode(handle, requested_mode) } != 0;
            use_color = changed_mode;
        }
    }
    let output = report::render(snapshot, Color::from_enabled(use_color));
    let write_result = stdout
        .write_all(output.as_bytes())
        .and_then(|()| stdout.flush());
    // Restore even if writing failed. Do not close a handle owned by stdout.
    // SAFETY: handle remains live and original_mode came from GetConsoleMode.
    if changed_mode && unsafe { SetConsoleMode(handle, original_mode) } == 0 && write_result.is_ok()
    {
        return Err(io::Error::last_os_error());
    }
    write_result
}

#[cfg(test)]
mod tests {
    use std::mem;

    use super::{MemoryStatus, VersionInfo};

    #[test]
    fn ffi_layouts_match_sdk() {
        assert_eq!(mem::size_of::<MemoryStatus>(), 64);
        assert_eq!(mem::size_of::<VersionInfo>(), 276);
    }
}
