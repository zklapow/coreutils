// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

// WASI platform support for tail

pub type Pid = i32;

pub struct ProcessChecker {
    pid: Pid,
}

impl ProcessChecker {
    pub fn new(process_id: Pid) -> Self {
        Self { pid: process_id }
    }

    // Borrowing mutably to be aligned with other implementations
    #[allow(clippy::wrong_self_convention)]
    pub fn is_dead(&mut self) -> bool {
        // WASI doesn't have process signals, assume process is alive
        false
    }
}

impl Drop for ProcessChecker {
    fn drop(&mut self) {}
}

pub fn supports_pid_checks(_pid: Pid) -> bool {
    // WASI doesn't support PID checks via signals
    false
}
