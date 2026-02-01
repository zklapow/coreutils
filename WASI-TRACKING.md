# WASI Coreutils Compilation Tracking

## Goal
Compile uutils/coreutils utilities for wasm32-wasip1 target and run them with wasmtime.

## Status Legend
- ⬜ Not started
- 🟡 In progress  
- ✅ Compiled successfully
- ⚠️ Compiled with warnings/issues
- ❌ Blocked/Failed

---

## Tier 1: Simple Text/File Utils (High Priority)

| Utility | Status | Notes |
|---------|--------|-------|
| cat | ✅ | Working with stdin, files, and pipes |
| ls | ✅ | Working, needs --dir mount in wasmtime |
| echo | ✅ | Working with simple output |
| basename | ✅ | Working, path manipulation |
| dirname | ✅ | Working, path manipulation |
| head | ✅ | Working with file slicing |
| tail | ❌ | Uses inotify/kqueue (platform-specific file monitoring) |
| wc | ✅ | Working with word/line/char counting |
| base32 | ✅ | Working |
| base64 | ✅ | Working |
| md5sum | ✅ | Working |
| sha1sum | ✅ | Working |
| sha256sum | ✅ | Working |
| sha384sum | ✅ | Working |
| sha512sum | ✅ | Working |
| sleep | ✅ | Working (takes ~2s for 1s due to wasmtime overhead) |
| touch | ✅ | Working with file creation/timestamp |
| true | ✅ | Working, returns 0 |
| false | ✅ | Working, returns 1 |
| yes | ✅ | Working (broken pipe on head -5 is expected) |

---

## Tier 2: Text Processing

| Utility | Status | Notes |
|---------|--------|-------|
| cut | ✅ | Working, field extraction |
| paste | ✅ | Working, merge lines |
| join | ✅ | Working, database-style join |
| comm | ✅ | Working, compare sorted files |
| uniq | ✅ | Working, remove duplicates |
| tr | ✅ | Working, character translation |
| expand | ✅ | Working, tab to spaces |
| unexpand | ✅ | Working, spaces to tab |
| fold | ✅ | Working, wrap lines |
| fmt | ✅ | Working, format paragraphs |
| seq | ✅ | Working, number sequences |
| test | ❌ | Requires extensive uucore changes for MetadataExt/permissions |
| printenv | ✅ | Working, environment variables |
| printf | ✅ | Working, formatted output |
| tac | ❌ | Uses memmap which doesn't work with stdin on WASI |
| tee | ✅ | Working, pipe to file |

---

## Tier 3: File Operations (May Need Fixes)

| Utility | Status | Notes |
|---------|--------|-------|
| cp | ❌ | Complex - requires symlink/platform support |
| mv | ❌ | Complex - requires EXDEV handling, rename symlinks |
| rm | ✅ | Working, removes files and directories |
| rmdir | ✅ | Working, removes empty directories |
| mkdir | ✅ | Working, creates directories |
| ln | ❌ | Symlinks not supported on WASI |
| link | ❌ | Hard links not supported on WASI |
| date | ✅ | Working, shows current date/time |
| du | ❌ | Requires device ID support (MetadataExt) |
| df | ❌ | Returns empty list on WASI (no mount info) |
| chmod | ❌ | Requires permission support |
| chown | ❌ | Requires permission support |

---

## Known Blocked/Incompatible

| Utility | Status | Blocker |
|---------|--------|---------|
| sort | ❌ | ctrlc crate |
| more | ❌ | crossterm |
| expr | ❌ | onig (C lib) |
| hostname | ❌ | hostname crate |
| dir/vdir | ❌ | hostname |

---

## Build Commands

Single utility:
```bash
cargo build --target wasm32-wasip1 --no-default-features --features "UTIL_NAME"
```

Multiple utilities:
```bash
cargo build --target wasm32-wasip1 --no-default-features --features "util1 util2 util3"
```

---

## Testing

```bash
# Test with wasmtime
~/.wasmtime/bin/wasmtime run --dir /tmp ./target/wasm32-wasip1/debug/coreutils.wasm UTIL_NAME [ARGS]

# Example
echo "test" | ~/.wasmtime/bin/wasmtime run ./target/wasm32-wasip1/debug/coreutils.wasm cat
```
