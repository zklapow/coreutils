// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

// spell-checker:ignore wasi

/// WASI implementation of is_unsafe_overwrite.
///
/// For WASI, we conservatively return false (meaning "not unsafe") since
/// WASI doesn't provide the low-level file descriptor operations needed
/// to properly detect this condition (like lseek, fcntl).
/// This is a safe default that prevents false positives.
pub fn is_unsafe_overwrite<I, O>(_input: &I, _output: &O) -> bool {
    false
}
