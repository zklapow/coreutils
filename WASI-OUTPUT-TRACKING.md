# WASI Output Capture Update Tracking

This document tracks the status of updating coreutils to support output capture for brush integration.

## Summary

- **Total WASI-ported utilities**: 38
- **Updated with output capture**: 38 ✅ (100% COMPLETE)
- **Remaining to update**: 0

## Completion Status

All WASI-ported utilities have been updated with output capture support!

### Tier 1 - Basic (19 utilities) ✅ COMPLETE

| Utility | WASI Status | Output Capture | Notes |
|---------|-------------|----------------|-------|
| cat | ✅ Working | ✅ Done | Uses stdout().lock() |
| ls | ✅ Working | ✅ Done | Uses stdout().lock() |
| echo | ✅ Working | ✅ Done | Uses output macros |
| basename | ✅ Working | ✅ Done | Uses output macros |
| dirname | ✅ Working | ✅ Done | Uses output macros |
| head | ✅ Working | ✅ Done | Uses stdout().lock() |
| tail | ✅ Working | ✅ Done | Uses stdout().lock() |
| wc | ✅ Working | ✅ Done | Uses stdout().lock() |
| base32 | ✅ Working | ✅ Done | Uses output macros |
| base64 | ✅ Working | ✅ Done | Uses output macros |
| md5sum | ✅ Working | ✅ Done | Uses output macros |
| sha1sum | ✅ Working | ✅ Done | Uses output macros |
| sha256sum | ✅ Working | ✅ Done | Uses output macros |
| sha384sum | ✅ Working | ✅ Done | Uses output macros |
| sha512sum | ✅ Working | ✅ Done | Uses output macros |
| sleep | ✅ Working | ✅ Done | Uses output macros |
| touch | ✅ Working | ✅ Done | Uses output macros |
| true | ✅ Working | ✅ Done | Uses output macros |
| false | ✅ Working | ✅ Done | Uses output macros |
| yes | ✅ Working | ✅ Done | Uses stdout().lock() |

### Tier 2 - Text Processing (15 utilities) ✅ COMPLETE

| Utility | WASI Status | Output Capture | Notes |
|---------|-------------|----------------|-------|
| cut | ✅ Working | ✅ Done | Uses stdout().lock() |
| paste | ✅ Working | ✅ Done | Uses stdout().lock() |
| join | ✅ Working | ✅ Done | Uses output macros |
| comm | ✅ Working | ✅ Done | Uses stdout().lock() |
| uniq | ✅ Working | ✅ Done | Uses stdout().lock() |
| tr | ✅ Working | ✅ Done | Uses stdout().lock() |
| expand | ✅ Working | ✅ Done | Uses stdout().lock() |
| unexpand | ✅ Working | ✅ Done | Uses stdout().lock() |
| fold | ✅ Working | ✅ Done | Uses stdout().lock() |
| fmt | ✅ Working | ✅ Done | Uses stdout().lock() |
| seq | ✅ Working | ✅ Done | Uses stdout().lock() |
| test | ✅ Working | ✅ Done | No output changes needed |
| printenv | ✅ Working | ✅ Done | Uses stdout().lock() |
| printf | ✅ Working | ✅ Done | Uses output macros |
| tee | ✅ Working | ✅ Done | Uses output macros |

### Tier 3 - File Operations (6 utilities) ✅ COMPLETE

| Utility | WASI Status | Output Capture | Notes |
|---------|-------------|----------------|-------|
| cp | ✅ Working | ✅ Done | Uses output macros |
| mv | ✅ Working | ✅ Done | Uses output macros |
| rm | ✅ Working | ✅ Done | Uses output macros |
| rmdir | ✅ Working | ✅ Done | Uses output macros |
| mkdir | ✅ Working | ✅ Done | Uses output macros |
| date | ✅ Working | ✅ Done | Uses stdout().lock() |

### Blocked Utilities (13 utilities)

These utilities are blocked from WASI porting for other reasons:

| Utility | Blocked Reason |
|---------|----------------|
| sort | ctrlc crate (signals) |
| more | crossterm dependency |
| expr | onig (regex) |
| hostname | dns-lookup dependency |
| dir/vdir | hostname dependency |
| ln | WASI symlink API differences |
| link | WASI symlink API differences |
| chmod | WASI has no permission model |
| chown | WASI has no permission model |
| du | MetadataExt device ID |
| df | No mount info available |
| tac | memmap doesn't work with stdin |

## Output Capture System

The output capture system in `uucore::output` provides:

### API Functions

- **`capture_stdout(writer, f)`** - Execute code with stdout redirected to a writer
- **`capture_output(stdout, stderr, f)`** - Execute code with both stdout and stderr redirected
- **`stdout()` / `stderr()`** - Get current writers (respect redirection)
- **`output_print!` / `output_println!`** - Macros that respect redirection
- **`output_eprint!` / `output_eprintln!`** - Stderr macros that respect redirection

### Usage Pattern for Utilities

For utilities that write to stdout/stderr:

```rust
// Instead of:
print!("Hello {}", name);
println!("Done");

// Use:
uucore::output_print!("Hello {}", name);
uucore::output_println!("Done");
```

For utilities with buffered output:

```rust
// Instead of:
let mut writer = BufWriter::new(io::stdout().lock());

// Use:
use uucore::output::stdout;
let mut writer = BufWriter::new(stdout().lock());
```

### Usage for Embedding (e.g., brush)

```rust
use uucore::output;

let mut stdout_buf = Vec::new();
let mut stderr_buf = Vec::new();

let exit_code = output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
    uu_cat::uumain(args)
});

// stdout_buf now contains the captured output
```

## Implementation Details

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

### The Stdout Type

The `Stdout` type is a drop-in replacement for `std::io::Stdout`:

```rust
pub struct Stdout;

impl Stdout {
    pub fn lock(&self) -> StdoutLock;
}

pub struct StdoutLock;

impl Write for StdoutLock {
    // Writes to captured buffer if redirection is active
    // Otherwise writes to real stdout
}
```

## Build Commands

To build all utilities with output capture support:

```bash
cargo build --target wasm32-wasip1 --no-default-features \
  --features "cat ls echo basename dirname head tail wc base32 base64 md5sum sha1sum sha256sum sha384sum sha512sum sleep touch true false yes cut paste join comm uniq tr expand unexpand fold fmt seq test printenv printf tee cp mv rm rmdir mkdir date"
```

## Testing Output Capture

```rust
#[test]
fn test_capture() {
    let mut output = Vec::new();
    
    let result = uucore::output::capture_stdout(&mut output, || {
        uu_echo::uumain(std::iter::once("hello".into()))
    });
    
    assert_eq!(String::from_utf8(output).unwrap(), "hello\n");
}
```

## Documentation

- Main WASI documentation: `WASI.md`
- API documentation: See `uucore::output` module docs
- Embedding guide: See "Embedding in Applications" section in WASI.md

## Notes

- All utilities using `uucore::show!`, `uucore::show_error!`, etc. macros already output to stderr through those macros
- The `output_*` macros automatically fall back to regular stdout/stderr when no redirection is active
- Some utilities (cat, ls, head, tail, etc.) use `stdout().lock()` for performance with buffered I/O
- All 38 WASI-ported utilities have been verified to build successfully

## License

Same as uutils/coreutils - MIT License.
