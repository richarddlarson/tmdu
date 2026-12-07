//! Peak memory of a finished run on Windows, where hyperfine doesn't record it (spec 13 §3,
//! D-066): the process's peak working set, its resident memory, read from its handle after it
//! exits. Only `xtask` uses this; nothing here is in tmdu.

#![allow(unsafe_code)] // D-066: one Windows call, with a SAFETY comment; xtask is never shipped.

use std::mem::size_of;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::{Command, Stdio};

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};

/// Runs `program` with `args` `runs` times, its output discarded, and returns the highest peak
/// working set in bytes.
pub fn peak_working_set(program: &Path, args: &[&str], runs: u32) -> Result<u64, String> {
    let mut highest = 0;
    for _ in 0..runs.max(1) {
        let mut child = Command::new(program)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("can't run {}: {e}", program.display()))?;
        let status = child
            .wait()
            .map_err(|e| format!("waiting for {}: {e}", program.display()))?;
        if !status.success() {
            return Err(format!("{} failed ({status})", program.display()));
        }
        // The handle stays open until `child` is dropped, so the finished process's counters can
        // still be read.
        let handle = child.as_raw_handle() as HANDLE;
        let size = u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS>()).unwrap_or(u32::MAX);
        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: size,
            PageFaultCount: 0,
            PeakWorkingSetSize: 0,
            WorkingSetSize: 0,
            QuotaPeakPagedPoolUsage: 0,
            QuotaPagedPoolUsage: 0,
            QuotaPeakNonPagedPoolUsage: 0,
            QuotaNonPagedPoolUsage: 0,
            PagefileUsage: 0,
            PeakPagefileUsage: 0,
        };
        // SAFETY: `handle` is the child's process handle, owned by `child`, which outlives the
        // call and was opened with full access; `counters` is a live local of `size` bytes.
        let ok = unsafe { K32GetProcessMemoryInfo(handle, &raw mut counters, size) };
        if ok == 0 {
            return Err(format!(
                "can't read the peak memory of {}: {}",
                program.display(),
                std::io::Error::last_os_error()
            ));
        }
        highest = highest.max(counters.PeakWorkingSetSize as u64);
    }
    Ok(highest)
}
