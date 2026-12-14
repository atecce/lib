//! Perl's interpreter in a Rust process: lib's Perl modules (equities/perl)
//! loaded once and their subs called by name, in the process, without a
//! fork and a pipe a call. An [`Interpreter`] belongs to the thread that
//! made it; a [`Perl`] keeps one on a thread of its own and takes calls
//! from any thread.

use std::ffi::{CString, c_char, c_int, c_void};
use std::fmt;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::{Once, mpsc};

unsafe extern "C" {
    fn pl_init();
    fn pl_new(inc: *const c_char) -> *mut c_void;
    fn pl_eval(p: *mut c_void, code: *const c_char, failed: *mut c_int, len: *mut usize) -> *mut c_char;
    fn pl_call(p: *mut c_void, name: *const c_char, args: *const *const c_char, lens: *const usize, n: c_int, failed: *mut c_int, len: *mut usize) -> *mut c_char;
    fn pl_free_string(s: *mut c_char);
    fn pl_destroy(p: *mut c_void);
}

static INIT: Once = Once::new();

/// What went wrong: Perl's own message when it died.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The interpreter didn't start.
    Start,
    /// An argument or a name had a NUL byte in it.
    Nul,
    /// Perl died, with this message.
    Died(String),
    /// The thread a [`Perl`] keeps its interpreter on is gone.
    Gone,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Start => write!(f, "Perl's interpreter didn't start"),
            Error::Nul => write!(f, "a NUL byte in a string for Perl"),
            Error::Died(message) => write!(f, "Perl died: {}", message.trim_end()),
            Error::Gone => write!(f, "Perl's thread is gone"),
        }
    }
}

impl std::error::Error for Error {}

/// One Perl interpreter, used by the thread that made it (it is neither
/// Send nor Sync).
pub struct Interpreter(NonNull<c_void>);

impl Interpreter {
    /// An interpreter whose @INC starts with `inc`, the directory lib's
    /// modules are in.
    pub fn new(inc: &Path) -> Result<Self, Error> {
        INIT.call_once(|| unsafe { pl_init() });
        let inc = CString::new(inc.to_string_lossy().as_bytes()).map_err(|_| Error::Nul)?;
        NonNull::new(unsafe { pl_new(inc.as_ptr()) }).map(Interpreter).ok_or(Error::Start)
    }

    /// Loads the module `name` ("Patterns", "Statement").
    pub fn require(&self, name: &str) -> Result<(), Error> {
        self.eval(&format!("require {name}; 1")).map(|_| ())
    }

    /// The value of `code`, evaluated as a string of Perl.
    pub fn eval(&self, code: &str) -> Result<Option<String>, Error> {
        let code = CString::new(code).map_err(|_| Error::Nul)?;
        let (mut failed, mut len) = (0, 0);
        let out = unsafe { pl_eval(self.0.as_ptr(), code.as_ptr(), &mut failed, &mut len) };
        text(result(out, len, failed))
    }

    /// The value of the sub `name` ("Patterns::first") called with `args`,
    /// in scalar context: None when it's undef.
    pub fn call(&self, name: &str, args: &[&str]) -> Result<Option<String>, Error> {
        let args: Vec<&[u8]> = args.iter().map(|a| a.as_bytes()).collect();
        text(self.call_bytes(name, &args))
    }

    /// As [`Interpreter::call`], with bytes in and out, as Perl has them
    /// (a filing that isn't UTF-8).
    pub fn call_bytes(&self, name: &str, args: &[&[u8]]) -> Result<Option<Vec<u8>>, Error> {
        let name = CString::new(name).map_err(|_| Error::Nul)?;
        let pointers: Vec<*const c_char> = args.iter().map(|a| a.as_ptr() as *const c_char).collect();
        let lens: Vec<usize> = args.iter().map(|a| a.len()).collect();
        let (mut failed, mut len) = (0, 0);
        let out = unsafe { pl_call(self.0.as_ptr(), name.as_ptr(), pointers.as_ptr(), lens.as_ptr(), args.len() as c_int, &mut failed, &mut len) };
        result(out, len, failed)
    }
}

impl Drop for Interpreter {
    fn drop(&mut self) {
        unsafe { pl_destroy(self.0.as_ptr()) }
    }
}

/// The bytes Perl gave back (`len` of them), freed, as a value or, when it
/// died, an error.
fn result(out: *mut c_char, len: usize, failed: c_int) -> Result<Option<Vec<u8>>, Error> {
    let bytes = (!out.is_null()).then(|| {
        let b = unsafe { std::slice::from_raw_parts(out as *const u8, len) }.to_vec();
        unsafe { pl_free_string(out) };
        b
    });
    if failed != 0 { Err(Error::Died(String::from_utf8_lossy(&bytes.unwrap_or_default()).into_owned())) } else { Ok(bytes) }
}

/// A value as text (lossily, where it isn't UTF-8).
fn text(value: Result<Option<Vec<u8>>, Error>) -> Result<Option<String>, Error> {
    value.map(|v| v.map(|b| String::from_utf8_lossy(&b).into_owned()))
}

type Reply = mpsc::Sender<Result<Option<String>, Error>>;

/// An interpreter on a thread of its own, its modules loaded, taking calls
/// from any thread (one at a time, in order).
#[derive(Clone)]
pub struct Perl(mpsc::Sender<(String, Vec<String>, Reply)>);

impl Perl {
    /// Starts the thread: an interpreter with `inc` first on @INC, and the
    /// `modules` loaded.
    pub fn spawn(inc: &Path, modules: &[&str]) -> Result<Self, Error> {
        let (calls, received) = mpsc::channel::<(String, Vec<String>, Reply)>();
        let (started, start) = mpsc::channel();
        let inc = inc.to_path_buf();
        let modules: Vec<String> = modules.iter().map(|m| m.to_string()).collect();
        std::thread::spawn(move || {
            let perl = match Interpreter::new(&inc).and_then(|p| modules.iter().try_for_each(|m| p.require(m)).map(|_| p)) {
                Ok(perl) => { let _ = started.send(Ok(())); perl }
                Err(e) => { let _ = started.send(Err(e)); return }
            };
            for (name, args, reply) in received {
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                let _ = reply.send(perl.call(&name, &args));
            }
        });
        start.recv().map_err(|_| Error::Gone)??;
        Ok(Perl(calls))
    }

    /// The value of the sub `name` called with `args` (as
    /// [`Interpreter::call`]), waiting for it.
    pub fn call(&self, name: &str, args: &[&str]) -> Result<Option<String>, Error> {
        let (reply, answer) = mpsc::channel();
        self.0.send((name.to_string(), args.iter().map(|a| a.to_string()).collect(), reply)).map_err(|_| Error::Gone)?;
        answer.recv().map_err(|_| Error::Gone)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// lib's Perl: equities/perl.
    fn modules() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../equities/perl")
    }

    #[test]
    fn calls_a_declared_pattern() {
        let perl = Interpreter::new(&modules()).unwrap();
        perl.require("Patterns").unwrap();
        assert_eq!(perl.call("Patterns::first", &["figure", "(1,234)"]).unwrap().as_deref(), Some("(1,234)"));
        assert_eq!(perl.call("Patterns::first", &["figure", "Total assets"]).unwrap(), None);
        assert_eq!(
            perl.call("Patterns::first", &["long_date", "As of September 30, 2026 and December 31, 2025"]).unwrap().as_deref(),
            Some("September\t30\t2026")
        );
        assert_eq!(perl.call("Patterns::all", &["unit", "(in millions) ... (in thousands)"]).unwrap().as_deref(), Some("millions\nthousands"));
    }

    #[test]
    fn a_death_is_an_error() {
        let perl = Interpreter::new(&modules()).unwrap();
        perl.require("Patterns").unwrap();
        assert!(matches!(perl.call("Patterns::first", &["no such pattern", "x"]), Err(Error::Died(m)) if m.contains("no pattern")));
        assert!(matches!(perl.require("NoSuchModule"), Err(Error::Died(_))));
    }

    /// Perl's system calls, in the process: what replaces the shell.
    #[test]
    fn makes_system_calls() {
        let perl = Interpreter::new(&modules()).unwrap();
        assert_eq!(perl.eval("$$").unwrap(), Some(std::process::id().to_string()));
        assert_eq!(perl.eval("-d '/' ? 'dir' : 'not'").unwrap().as_deref(), Some("dir"));
        assert_eq!(perl.eval("require POSIX; POSIX::floor(2.5)").unwrap().as_deref(), Some("2"));
    }

    #[test]
    fn one_interpreter_serves_threads() {
        let perl = Perl::spawn(&modules(), &["Patterns"]).unwrap();
        let handles: Vec<_> = (0..4)
            .map(|i| {
                let perl = perl.clone();
                std::thread::spawn(move || perl.call("Patterns::first", &["accession", &format!("0001628280-26-06952{i}")]).unwrap())
            })
            .collect();
        for (i, h) in handles.into_iter().enumerate() {
            assert_eq!(h.join().unwrap(), Some(format!("0001628280\t26\t06952{i}")));
        }
    }
}
