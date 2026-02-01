// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

//! Output capture support for busybox-style integration

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

use std::sync::LazyLock;

thread_local! {
    static STDOUT_OVERRIDE: RefCell<Option<OutputHandle>> = RefCell::new(None);
    static STDERR_OVERRIDE: RefCell<Option<OutputHandle>> = RefCell::new(None);
}

// SAFETY: This is a singleton reference to stdout that lives for the entire program.
// We only use it when there's no output redirection active, so it's always valid.
static STDOUT_REF: LazyLock<&'static io::Stdout> = LazyLock::new(|| {
    let stdout = Box::new(io::stdout());
    let ptr = Box::into_raw(stdout);
    unsafe { &*ptr }
});

// SAFETY: This is a singleton reference to stderr that lives for the entire program.
// We only use it when there's no output redirection active, so it's always valid.
static STDERR_REF: LazyLock<&'static io::Stderr> = LazyLock::new(|| {
    let stderr = Box::new(io::stderr());
    let ptr = Box::into_raw(stderr);
    unsafe { &*ptr }
});

pub struct OutputHandle {
    writer: Rc<RefCell<dyn Write>>,
}

impl OutputHandle {
    fn new<W: Write + 'static>(writer: W) -> Self {
        Self {
            writer: Rc::new(RefCell::new(writer)),
        }
    }

    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        self.writer.borrow_mut().write(buf)
    }

    pub fn flush(&self) -> io::Result<()> {
        self.writer.borrow_mut().flush()
    }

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

impl Clone for OutputHandle {
    fn clone(&self) -> Self {
        Self {
            writer: Rc::clone(&self.writer),
        }
    }
}

pub struct Stdout {
    _private: (),
}

pub struct StdoutLock {
    inner: StdoutLockInner,
}

enum StdoutLockInner {
    Redirected(OutputHandle),
    Real(io::StdoutLock<'static>),
}

impl Stdout {
    pub fn lock(&self) -> StdoutLock {
        STDOUT_OVERRIDE.with(|stdout_override| {
            if let Some(ref handle) = *stdout_override.borrow() {
                StdoutLock {
                    inner: StdoutLockInner::Redirected(handle.clone()),
                }
            } else {
                StdoutLock {
                    inner: StdoutLockInner::Real(STDOUT_REF.lock()),
                }
            }
        })
    }
}

impl Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.lock().write_all(buf)
    }
}

impl Write for StdoutLock {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match &mut self.inner {
            StdoutLockInner::Redirected(handle) => handle.write(buf),
            StdoutLockInner::Real(lock) => lock.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.inner {
            StdoutLockInner::Redirected(handle) => handle.flush(),
            StdoutLockInner::Real(lock) => lock.flush(),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match &mut self.inner {
            StdoutLockInner::Redirected(handle) => handle.write_all(buf),
            StdoutLockInner::Real(lock) => lock.write_all(buf),
        }
    }
}

pub fn stdout() -> Stdout {
    Stdout { _private: () }
}

pub struct Stderr {
    _private: (),
}

pub struct StderrLock {
    inner: StderrLockInner,
}

enum StderrLockInner {
    Redirected(OutputHandle),
    Real(io::StderrLock<'static>),
}

impl Stderr {
    pub fn lock(&self) -> StderrLock {
        STDERR_OVERRIDE.with(|stderr_override| {
            if let Some(ref handle) = *stderr_override.borrow() {
                StderrLock {
                    inner: StderrLockInner::Redirected(handle.clone()),
                }
            } else {
                StderrLock {
                    inner: StderrLockInner::Real(STDERR_REF.lock()),
                }
            }
        })
    }
}

impl Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.lock().write_all(buf)
    }
}

impl Write for StderrLock {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match &mut self.inner {
            StderrLockInner::Redirected(handle) => handle.write(buf),
            StderrLockInner::Real(lock) => lock.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.inner {
            StderrLockInner::Redirected(handle) => handle.flush(),
            StderrLockInner::Real(lock) => lock.flush(),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match &mut self.inner {
            StderrLockInner::Redirected(handle) => handle.write_all(buf),
            StderrLockInner::Real(lock) => lock.write_all(buf),
        }
    }
}

pub fn stderr() -> Stderr {
    Stderr { _private: () }
}

pub fn capture_stdout<W, F, R>(writer: &mut W, f: F) -> R
where
    W: Write + 'static,
    F: FnOnce() -> R,
{
    STDOUT_OVERRIDE.with(|stdout_override| {
        let handle = OutputHandle::new(WriterWrapper::new(writer));
        let old = stdout_override.borrow_mut().replace(handle);
        let result = f();
        if let Some(ref handle) = *stdout_override.borrow() {
            let _ = handle.flush();
        }
        *stdout_override.borrow_mut() = old;
        result
    })
}

pub fn capture_output<W1, W2, F, R>(stdout: &mut W1, stderr: &mut W2, f: F) -> R
where
    W1: Write + 'static,
    W2: Write + 'static,
    F: FnOnce() -> R,
{
    STDOUT_OVERRIDE.with(|stdout_override| {
        STDERR_OVERRIDE.with(|stderr_override| {
            let stdout_handle = OutputHandle::new(WriterWrapper::new(stdout));
            let stderr_handle = OutputHandle::new(WriterWrapper::new(stderr));
            let old_stdout = stdout_override.borrow_mut().replace(stdout_handle);
            let old_stderr = stderr_override.borrow_mut().replace(stderr_handle);
            let result = f();
            if let Some(ref handle) = *stdout_override.borrow() {
                let _ = handle.flush();
            }
            if let Some(ref handle) = *stderr_override.borrow() {
                let _ = handle.flush();
            }
            *stdout_override.borrow_mut() = old_stdout;
            *stderr_override.borrow_mut() = old_stderr;
            result
        })
    })
}

pub fn is_stdout_redirected() -> bool {
    STDOUT_OVERRIDE.with(|o| o.borrow().is_some())
}

pub fn is_stderr_redirected() -> bool {
    STDERR_OVERRIDE.with(|o| o.borrow().is_some())
}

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

unsafe impl<W> Send for WriterWrapper<W> {}
unsafe impl<W> Sync for WriterWrapper<W> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_stdout() {
        let mut output = Vec::new();
        let result = capture_stdout(&mut output, || {
            let stdout = stdout();
            let mut lock = stdout.lock();
            let _ = lock.write_all(b"Hello, World!");
            let _ = lock.flush();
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
            let mut stdout = stdout().lock();
            let _ = stdout.write_all(b"stdout");
        });
        assert_eq!(String::from_utf8(stdout_buf).unwrap(), "stdout");
    }
}
