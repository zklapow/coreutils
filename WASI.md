# WASI Support for uutils/coreutils

This document describes the WebAssembly System Interface (WASI) support for uutils/coreutils, allowing the utilities to run in sandboxed WebAssembly environments like wasmtime.

## Overview

uutils/coreutils has been successfully ported to compile for the `wasm32-wasip1` target, enabling these Unix utilities to run in WebAssembly runtimes. This is particularly useful for:

- Sandboxed shell environments in browsers or Node.js
- Cross-platform scripting without native dependencies
- AI agent frameworks requiring shell capabilities
- Containerized environments with WebAssembly

## Current Status

### Working Utilities (38/51)

**Tier 1 - Basic File/Text Operations (19/19)** ✅
- `cat` - File concatenation with stdin/files/pipes
- `ls` - Directory listing (requires `--dir` mount)
- `echo` - Simple output
- `basename` / `dirname` - Path manipulation
- `head` / `tail` - File slicing (tail without `-f` follow mode)
- `wc` - Word/line/character counting
- `base32` / `base64` - Encoding/decoding
- `md5sum`, `sha1sum`, `sha256sum`, `sha384sum`, `sha512sum` - Hashing
- `sleep` - Timing delays
- `touch` - File creation/timestamp modification
- `true` / `false` / `yes` - Boolean utilities

**Tier 2 - Text Processing (15/15)** ✅
- `cut` - Field extraction
- `paste` - Merge lines
- `join` - Database-style join
- `comm` - Compare sorted files
- `uniq` - Remove duplicates
- `tr` - Character translation
- `expand` / `unexpand` - Tab/space conversion
- `fold` - Line wrapping
- `fmt` - Paragraph formatting
- `seq` - Number sequences
- `test` - File/directory checks, string comparisons, conditionals
- `printenv` - Environment variables
- `printf` - Formatted output
- `tee` - Pipe to file

**Tier 3 - File Operations (6/12)** ✅
- `cp` - File copy (symlinks not supported)
- `mv` - Move/rename files
- `rm` - Remove files
- `rmdir` - Remove directories
- `mkdir` - Create directories
- `date` - Display date/time

### Blocked Utilities (13)

**WASI Platform Limitations:**
- `ln`, `link` - Symlinks/hard links not supported in WASI
- `chmod`, `chown` - No permission system in WASI
- `du` - Requires device ID support (MetadataExt)
- `df` - No mount information available
- `tac` - Memory mapping incompatible with WASI stdin

**External Dependencies:**
- `sort` - Uses ctrlc crate for signal handling
- `more` - Uses crossterm for terminal control
- `expr` - Uses onig (C regex library)
- `hostname` - Uses hostname crate
- `dir`, `vdir` - Depend on hostname

## Building for WASI

### Prerequisites

```bash
# Install Rust wasm32-wasip1 target
rustup target add wasm32-wasip1

# Install wasmtime runtime
curl https://wasmtime.dev/install.sh -sSf | bash
```

### Build Commands

**Single utility:**
```bash
cargo build --target wasm32-wasip1 --no-default-features --features "cat"
```

**Multiple utilities:**
```bash
cargo build --target wasm32-wasip1 --no-default-features --features "cat ls cp mv"
```

**All working utilities:**
```bash
cargo build --target wasm32-wasip1 --no-default-features --features "cat ls echo basename dirname head tail wc base32 base64 md5sum sha1sum sha256sum sha384sum sha512sum sleep touch true false yes cut paste join comm uniq tr expand unexpand fold fmt seq test printenv printf tee cp mv rm rmdir mkdir date"
```

The compiled binary will be at:
```
./target/wasm32-wasip1/debug/coreutils.wasm
```

## Testing

### Basic Testing with wasmtime

```bash
# Test cat with stdin
echo "Hello WASI" | wasmtime run ./target/wasm32-wasip1/debug/coreutils.wasm cat

# Test ls (requires directory to be mounted)
wasmtime run --dir /tmp ./target/wasm32-wasip1/debug/coreutils.wasm ls -la /tmp

# Test cp
echo "test" > /tmp/a.txt
wasmtime run --dir /tmp ./target/wasm32-wasip1/debug/coreutils.wasm cp /tmp/a.txt /tmp/b.txt

# Test date
wasmtime run ./target/wasm32-wasip1/debug/coreutils.wasm date

# Test md5sum
echo "test" | wasmtime run ./target/wasm32-wasip1/debug/coreutils.wasm md5sum
```

### Important: Directory Mounting

WASI requires explicit directory access grants. Always use `--dir` flag:

```bash
# Good - directory is mounted
wasmtime run --dir /tmp ./coreutils.wasm ls /tmp

# Bad - "failed to find a pre-opened file descriptor"
wasmtime run ./coreutils.wasm ls /tmp
```

### Relative Paths

When using relative paths, run from within the directory:

```bash
cd /tmp
echo "test" > file.txt
wasmtime run --dir . /path/to/coreutils.wasm cat file.txt
```

## Embedding in Applications (e.g., Brush Shell)

All WASI-ported utilities support output capture for embedding in applications like brush shell.

### Output Capture API

The `uucore::output` module provides thread-local output redirection:

```rust
use uucore::output;
use std::io::Write;

// Capture both stdout and stderr
let mut stdout_buf = Vec::new();
let mut stderr_buf = Vec::new();

let exit_code = output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
    uu_cat::uumain(args)
});

// stdout_buf now contains the captured output
println!("Captured: {}", String::from_utf8_lossy(&stdout_buf));
```

### API Functions

#### `capture_output(stdout, stderr, f)`
Execute a function with both stdout and stderr redirected to custom writers.

```rust
pub fn capture_output<W1, W2, F, R>(
    stdout: &mut W1,  // Any type implementing Write
    stderr: &mut W2,  // Any type implementing Write
    f: F              // Closure to execute
) -> R
where
    W1: Write + 'static,
    W2: Write + 'static,
    F: FnOnce() -> R;
```

#### `capture_stdout(writer, f)`
Execute a function with only stdout redirected.

```rust
pub fn capture_stdout<W, F, R>(
    writer: &mut W,   // Any type implementing Write
    f: F              // Closure to execute
) -> R
where
    W: Write + 'static,
    F: FnOnce() -> R;
```

#### `stdout()` / `stderr()`
Get stdout/stderr handles that respect redirection:

```rust
use uucore::output::stdout;

// Get handle (works with or without redirection active)
let stdout = stdout();

// Lock for buffered writing
let mut lock = stdout.lock();
lock.write_all(b"Hello")?;
```

### Complete Example: Shell Pipeline

```rust
use uucore::output;

fn run_pipeline() {
    // Step 1: cat file.txt
    let mut cat_output = Vec::new();
    output::capture_stdout(&mut cat_output, || {
        uu_cat::uumain(std::iter::once("file.txt".into()))
    });
    
    // Step 2: head -n 5 (reading from cat's output)
    let mut head_output = Vec::new();
    output::capture_stdout(&mut head_output, || {
        // Provide cat_output as stdin to head
        // (stdin redirection implementation depends on your setup)
        uu_head::uumain(vec!["-n", "5"].into_iter().map(Into::into))
    });
    
    println!("Result: {}", String::from_utf8_lossy(&head_output));
}
```

### How It Works

1. **Thread-local storage**: Redirection is stored per-thread using `thread_local!`
2. **Automatic fallback**: When not redirected, `stdout()` returns the real stdout
3. **Lock-based**: Uses `stdout().lock()` pattern for buffered I/O performance
4. **Buffered writers**: Works with `BufWriter` for efficient bulk output
5. **Flushing**: Automatically flushes before restoring original stdout

### Thread Safety

- Redirection is **thread-local** - capture only affects the current thread
- Safe to use in multi-threaded applications
- Each thread can have independent capture targets
- Real stdout/stderr are used when no redirection is active

### Utility Requirements

For output capture to work, utilities must use the output system:

**Good** (capturable):
```rust
use uucore::output::stdout;
let mut writer = BufWriter::new(stdout().lock());
writer.write_all(buffer)?;
```

**Bad** (bypasses capture):
```rust
let mut writer = BufWriter::new(io::stdout().lock());  // Bypasses capture!
```

All utilities in this WASI fork have been updated to use the capturable patterns.

## Key Architectural Changes

### 1. uucore FileInformation

**Problem:** WASI doesn't expose `st_dev`/`st_ino` through standard `Metadata`.

**Solution:** Added WASI-specific implementation using file size + modified time as approximation:

```rust
#[cfg(target_os = "wasi")]
impl PartialEq for FileInformation {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self.0.modified() == other.0.modified()
            && self.0.is_file() == other.0.is_file()
    }
}
```

### 2. Process Information Stubs

**Problem:** WASI doesn't support `libc::geteuid()`, `getpid()`, etc.

**Solution:** Added conditional compilation with sensible defaults:

```rust
#[cfg(target_os = "wasi")]
pub fn geteuid() -> uid_t { 0 }

#[cfg(target_os = "wasi")]
pub fn getpid() -> pid_t { 1 }
```

### 3. File Mode/Permissions

**Problem:** WASI has no umask or permission system.

**Solution:** `get_umask()` returns 0 (no mask), permission checks assume allowed.

### 4. Path Terminator Check

**Problem:** WASI paths use forward slashes like Unix but don't have `unix` cfg.

**Solution:** Added explicit WASI implementation:

```rust
#[cfg(target_os = "wasi")]
pub fn path_ends_with_terminator(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .last()
        .is_some_and(|&byte| byte == b'/')
}
```

### 5. Symlink Handling

**Problem:** WASI supports symlinks but with different APIs.

**Solution:** Utilities that create symlinks (cp) return "unsupported" error gracefully while still working for regular file operations.

### 6. Platform Abstraction Strategy

**Key Decision:** Use `#[cfg(unix)]` for Unix-specific code, add `#[cfg(target_os = "wasi")]` as separate implementations rather than extending `unix`.

This allows:
- Unix code to remain unchanged
- WASI to have its own simplified implementations
- Clear separation of concerns

Example from `cp`:
```rust
#[cfg(unix)]
{ /* full Unix implementation */ }

#[cfg(target_os = "wasi")]
{ /* WASI simplified version */ }

#[cfg(windows)]
{ /* Windows implementation */ }
```

### 7. Output Capture System

**Problem:** Utilities need to support output capture for embedding in shells.

**Solution:** Created `uucore::output` module with:
- `Stdout`/`Stderr` types with `.lock()` method
- Thread-local redirection storage
- `capture_output()`/`capture_stdout()` functions
- Drop-in replacement for `std::io::stdout()`

All 38 WASI-ported utilities have been updated to use this system.

## Design Philosophy

1. **Graceful Degradation:** If a feature isn't supported (symlinks, permissions), return clear error messages rather than crashing.

2. **Feature Parity Where Possible:** Most text processing utilities work 100% because they don't need platform-specific features.

3. **Explicit Platform Support:** Rather than hacking around with `not(windows)` style cfgs, add explicit WASI support.

4. **Minimal Changes:** Keep Unix implementations untouched, add WASI as parallel implementations.

5. **Output Capture:** All utilities support embedding through the `uucore::output` API.

## Known Limitations

1. **No Signal Handling:** `ctrl-c` during operations isn't supported (affects `sort`)

2. **No Process Model:** Can't spawn child processes or use process groups

3. **Limited Metadata:** No device IDs, inodes, or fine-grained permissions

4. **Directory Access:** Must explicitly mount directories with `--dir`

5. **Performance:** File operations through wasmtime have ~2x overhead compared to native

## Future Work

- Investigate `sort` utility support with alternative signal handling
- Add more Tier 3 utilities (du, df with mock data)
- Optimize FileInformation comparison for WASI
- Add CI testing for WASI target
- Add stdin redirection support for complete pipeline simulation

## References

- [WASI Preview 1](https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md)
- [wasmtime](https://wasmtime.dev/)
- [WASHM Project](https://was.hm/) - Brush shell running in WASM
- [uutils/coreutils](https://github.com/uutils/coreutils)

## License

Same as uutils/coreutils - MIT License.
