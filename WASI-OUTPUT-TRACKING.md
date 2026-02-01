# WASI Output Capture Update Tracking

This document tracks the status of updating coreutils to support output capture for brush integration.

## Summary

- **Total WASI-ported utilities**: 38
- **Updated with output capture**: 19 (Tier 1 complete)
- **Remaining to update**: 19 (Tier 2 & 3)

## Output Capture System

The output capture system in `uucore::output` provides:

- `capture_stdout()` - Execute code with stdout redirected to a writer
- `capture_output()` - Execute code with both stdout and stderr redirected
- `stdout()` / `stderr()` - Get current writers (respect redirection)
- `output_print!` / `output_println!` - Macros that respect redirection
- `output_eprint!` / `output_eprintln!` - Stderr macros that respect redirection

## Update Requirements

For each utility, the following changes are needed:

1. **Cargo.toml**: Add `"output"` feature to uucore dependency
2. **Source files**: Replace I/O calls:
   - `print!` → `uucore::output_print!`
   - `println!` → `uucore::output_println!`
   - `eprint!` → `uucore::output_eprint!`
   - `eprintln!` → `uucore::output_eprintln!`
   - `io::stdout()` → `uucore::output::stdout()`
   - `io::stderr()` → `uucore::output::stderr()`

## Status by Utility

### Tier 1 - Basic (18 utilities) ✅ COMPLETE

| Utility | WASI Status | Output Capture | Priority |
|---------|-------------|----------------|----------|
| cat | ✅ Working | ✅ Done | High |
| ls | ✅ Working | ✅ Done | High |
| echo | ✅ Working | ✅ Done | - |
| basename | ✅ Working | ✅ Done | Medium |
| dirname | ✅ Working | ✅ Done | Medium |
| head | ✅ Working | ✅ Done | High |
| tail | ✅ Working | ✅ Done | High |
| wc | ✅ Working | ✅ Done | Medium |
| base32 | ✅ Working | ✅ Done | Low |
| base64 | ✅ Working | ✅ Done | Low |
| md5sum | ✅ Working | ✅ Done | Low |
| sha1sum | ✅ Working | ✅ Done | Low |
| sha256sum | ✅ Working | ✅ Done | Low |
| sha384sum | ✅ Working | ✅ Done | Low |
| sha512sum | ✅ Working | ✅ Done | Low |
| sleep | ✅ Working | ✅ Done | Medium |
| touch | ✅ Working | ✅ Done | Medium |
| true | ✅ Working | ✅ Done | Low |
| false | ✅ Working | ✅ Done | Low |
| yes | ✅ Working | ✅ Done | Low |

### Tier 2 - Text Processing (15 utilities) ⏳ PENDING

| Utility | WASI Status | Output Capture | Priority |
|---------|-------------|----------------|----------|
| cut | ✅ Working | ⏳ Pending | Medium |
| paste | ✅ Working | ⏳ Pending | Medium |
| join | ✅ Working | ⏳ Pending | Medium |
| comm | ✅ Working | ⏳ Pending | Medium |
| uniq | ✅ Working | ⏳ Pending | Medium |
| tr | ✅ Working | ⏳ Pending | Medium |
| expand | ✅ Working | ⏳ Pending | Low |
| unexpand | ✅ Working | ⏳ Pending | Low |
| fold | ✅ Working | ⏳ Pending | Low |
| fmt | ✅ Working | ⏳ Pending | Low |
| seq | ✅ Working | ⏳ Pending | Low |
| test | ✅ Working | ⏳ Pending | High |
| printenv | ✅ Working | ⏳ Pending | Medium |
| printf | ✅ Working | ⏳ Pending | Medium |
| tee | ✅ Working | ⏳ Pending | Medium |

### Tier 3 - File Operations (6 utilities) ⏳ PENDING

| Utility | WASI Status | Output Capture | Priority |
|---------|-------------|----------------|----------|
| cp | ✅ Working | ⏳ Pending | High |
| mv | ✅ Working | ⏳ Pending | High |
| rm | ✅ Working | ⏳ Pending | High |
| rmdir | ✅ Working | ⏳ Pending | Medium |
| mkdir | ✅ Working | ⏳ Pending | Medium |
| date | ✅ Working | ⏳ Pending | Medium |

### Blocked Utilities (13 utilities)

These utilities are blocked from WASI porting for other reasons and don't need output capture updates:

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

## Priority Guidelines

- **High**: Used frequently in shell scripts, critical for brush integration
- **Medium**: Commonly used but less critical
- **Low**: Rarely used or simple utilities with minimal output

## Notes

- All utilities using `uucore::show!`, `uucore::show_error!`, etc. macros already output to stderr through those macros
- The `output_*` macros automatically fall back to regular stdout/stderr when no redirection is active
- Utilities that write directly to stdout via `write_all` need to use `uucore::output::stdout()` instead
- Some utilities (cat, tail) cannot fully replace `stdout().lock()` due to type constraints, but use output macros where possible

## Build Command

To build a utility with output capture support:

```bash
cargo build -p uu_<utility> --target wasm32-wasip1
```

The output feature is automatically included through the WASI port dependencies.

## Usage Example

```rust
use uucore::output;

let mut stdout_buf = Vec::new();
let mut stderr_buf = Vec::new();

let exit_code = output::capture_output(&mut stdout_buf, &mut stderr_buf, || {
    uu_echo::uumain(args)
});

// stdout_buf now contains the captured output
```
