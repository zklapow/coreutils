// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

//! Output capture support for busybox-style integration
//!
//! This module provides a mechanism for capturing stdout/stderr output
//! from utilities, allowing integration with tools like brush (WASM shell).
//!
//! # Usage
//!
//! For utilities that use the standard print! and println! macros, replace them
//! with the macros from this module:
//!
//! ```rust,ignore
//! // Instead of:
//! print!("Hello {}", name);
//! println!("Done");
//!
//! // Use:
//! uucore::output_print!("Hello {}", name);
//! uucore::output_println!("Done");
//! ```

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

/// A handle to a redirected output stream
pub struct OutputHandle {
    writer: Rc<RefCell<dyn Write>>,
}

impl OutputHandle {
    fn new<W: Write + 'static>(writer: W) -> Self {
        Self {
            writer: Rc::new(RefCell::new(writer)),
        }
    }

    /// Write to the output
    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        self.writer.borrow_mut().write(buf)
    }

    /// Flush the output
    pub fn flush(&self) -> io::Result<()> {
        self.writer.borrow_mut().flush()
    }

    /// Write all bytes
    pub fn write_all(&self, buf: &[u8]) -> io::Result<()> {
        self.writer.borrow_mut().write_all(buf)
    }
}

impl Write for OutputHandle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.borrow_mut().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.borrow_mut().flush()
    }
}

thread_local! {
    /// Thread-local stdout override
    static STDOUT_OVERRIDE: RefCell<Option<OutputHandle>> = RefCell::new(None);
    /// Thread-local stderr override
    static STDERR_OVERRIDE: RefCell<Option<OutputHandle>> = RefCell::new(None);
}

/// Execute a function with stdout captured to the given writer
///
/// # Example
/// ```ignore
/// use uucore::output::capture_stdout;
/// use std::io::Cursor;
///
/// let mut output = Vec::new();
/// let result = capture_stdout(&mut output, || {
///     // Your utility code here
///     42
/// });
/// ```
pub fn capture_stdout<W, F, R>(writer: &mut W, f: F) -> R
where
    W: Write + 'static,
    F: FnOnce() -> R,
{
    STDOUT_OVERRIDE.with(|stdout_override| {
        // Create a handle that wraps the writer
        let handle = OutputHandle::new(WriterWrapper::new(writer));

        // Store old value and set new one
        let old = stdout_override.borrow_mut().replace(handle);

        // Execute the function
        let result = f();

        // Flush before restoring
        if let Some(ref handle) = *stdout_override.borrow() {
            let _ = handle.flush();
        }

        // Restore old value
        *stdout_override.borrow_mut() = old;

        result
    })
}

/// Execute a function with both stdout and stderr captured
pub fn capture_output<W1, W2, F, R>(stdout: &mut W1, stderr: &mut W2, f: F) -> R
where
    W1: Write + 'static,
    W2: Write + 'static,
    F: FnOnce() -> R,
{
    STDOUT_OVERRIDE.with(|stdout_override| {
        STDERR_OVERRIDE.with(|stderr_override| {
            // Create handles
            let stdout_handle = OutputHandle::new(WriterWrapper::new(stdout));
            let stderr_handle = OutputHandle::new(WriterWrapper::new(stderr));

            // Store old values
            let old_stdout = stdout_override.borrow_mut().replace(stdout_handle);
            let old_stderr = stderr_override.borrow_mut().replace(stderr_handle);

            // Execute
            let result = f();

            // Flush
            if let Some(ref handle) = *stdout_override.borrow() {
                let _ = handle.flush();
            }
            if let Some(ref handle) = *stderr_override.borrow() {
                let _ = handle.flush();
            }

            // Restore
            *stdout_override.borrow_mut() = old_stdout;
            *stderr_override.borrow_mut() = old_stderr;

            result
        })
    })
}

/// Get the current stdout writer (either overridden or actual stdout)
pub fn stdout() -> Box<dyn Write> {
    STDOUT_OVERRIDE.with(|stdout_override| {
        let result: Box<dyn Write> = if let Some(ref handle) = *stdout_override.borrow() {
            Box::new(handle.clone())
        } else {
            Box::new(io::stdout())
        };
        result
    })
}

/// Get the current stderr writer (either overridden or actual stderr)
pub fn stderr() -> Box<dyn Write> {
    STDERR_OVERRIDE.with(|stderr_override| {
        let result: Box<dyn Write> = if let Some(ref handle) = *stderr_override.borrow() {
            Box::new(handle.clone())
        } else {
            Box::new(io::stderr())
        };
        result
    })
}

/// Check if stdout is currently redirected
pub fn is_stdout_redirected() -> bool {
    STDOUT_OVERRIDE.with(|o| o.borrow().is_some())
}

/// Check if stderr is currently redirected
pub fn is_stderr_redirected() -> bool {
    STDERR_OVERRIDE.with(|o| o.borrow().is_some())
}

impl Clone for OutputHandle {
    fn clone(&self) -> Self {
        Self {
            writer: Rc::clone(&self.writer),
        }
    }
}

/// Internal wrapper to allow using a mutable reference as a Write trait object
struct WriterWrapper<W> {
    writer: *mut W,
}

impl<W> WriterWrapper<W> {
    fn new(writer: &mut W) -> Self {
        Self { writer }
    }
}

impl<W: Write> Write for WriterWrapper<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        unsafe { (*self.writer).write(buf) }
    }

    fn flush(&mut self) -> io::Result<()> {
        unsafe { (*self.writer).flush() }
    }
}

// Safety: WriterWrapper is only used within a single thread and the lifetime
// is controlled by capture_stdout/capture_output functions
unsafe impl<W> Send for WriterWrapper<W> {}
unsafe impl<W> Sync for WriterWrapper<W> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_stdout() {
        let mut output = Vec::new();

        let result = capture_stdout(&mut output, || {
            // Write through the redirected stdout
            let mut stdout = stdout();
            let _ = stdout.write_all(b"Hello, World!");
            let _ = stdout.flush();
            42
        });

        assert_eq!(result, 42);
        assert_eq!(String::from_utf8(output).unwrap(), "Hello, World!");
    }

    #[test]
    fn test_capture_output() {
        let mut stdout_buf = Vec::new();
        let mut stderr_buf = Vec::new();

        capture_output(&mut stdout_buf, &mut stderr_buf, || {
            let mut stdout = stdout();
            let mut stderr = stderr();
            let _ = stdout.write_all(b"stdout output");
            let _ = stderr.write_all(b"stderr output");
            let _ = stdout.flush();
            let _ = stderr.flush();
        });

        assert_eq!(String::from_utf8(stdout_buf).unwrap(), "stdout output");
        assert_eq!(String::from_utf8(stderr_buf).unwrap(), "stderr output");
    }

    #[test]
    fn test_is_redirected() {
        let mut output = Vec::new();

        assert!(!is_stdout_redirected());

        capture_stdout(&mut output, || {
            assert!(is_stdout_redirected());
        });

        assert!(!is_stdout_redirected());
    }
}
