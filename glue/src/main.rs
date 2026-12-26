//! glued [SOCKET | --launchd]: the glue's server, in Rust. It speaks
//! glued.pl's protocol on the same Unix domain socket (equities/perl/Glue.pm
//! documents both), so glue.pl and every other client are unchanged. Some
//! operations are answered here, in Rust; every other request goes to
//! Glue::answer in a Perl interpreter this process holds (lib's perl
//! crate), with the modules glued.pl loads. An operation moves from Perl to
//! Rust by an arm in [`answer`]: Perl the dynamic side, Rust the static one,
//! C's calling convention between them.
//!
//! Answered in Rust:
//!
//!   ping              "pong"
//!   inverse ROW...    a square matrix's inverse (math::matrix::inverse):
//!                     each argument a row, its numbers separated by spaces;
//!                     the inverse's rows the same way; "-ERR singular"
//!
//! "--launchd": socket activation, as glued.pl's (pub.atec.glue.plist):
//! launchd's listening socket is standard input, and after 30 idle minutes
//! the process exits. Otherwise it makes its own socket (SOCKET, or
//! glued.pl's default) and stays.

use std::io::{BufRead, BufReader, Write};
use std::os::fd::FromRawFd;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, process, thread};

/// Seconds without a request after which a launchd-started process exits.
const IDLE: u64 = 30 * 60;

/// One request line to its whole response, as Glue::answer gives one: the
/// result's lines, dot-stuffed, then "."; or "-ERR ...".
fn answer(request: &str, perl: &perl::Perl) -> String {
    let request = request.trim_end_matches(['\r', '\n']);
    let mut args = request.split('\t');
    let result = match args.next().unwrap_or("") {
        "ping" => Ok(vec!["pong".to_string()]),
        "inverse" => inverse(args),
        _ => {
            return match perl.call("Glue::answer", &[request]) {
                Ok(Some(response)) => response,
                Ok(None) => "-ERR Glue::answer gave nothing\n".to_string(),
                Err(e) => format!("-ERR {}\n", e.to_string().replace('\n', " ")),
            };
        }
    };
    match result {
        Ok(lines) => {
            let mut out = String::new();
            for line in lines {
                if line.starts_with('.') { out.push('.') }
                out.push_str(&line);
                out.push('\n');
            }
            out + ".\n"
        }
        Err(e) => format!("-ERR {e}\n"),
    }
}

/// `inverse ROW...`: rows of space-separated numbers in, the inverse's out.
fn inverse<'a>(rows: impl Iterator<Item = &'a str>) -> Result<Vec<String>, String> {
    let m = rows
        .map(|row| row.split_whitespace().map(|x| x.parse::<f64>().map_err(|_| format!("not a number: {x}"))).collect())
        .collect::<Result<Vec<Vec<f64>>, String>>()?;
    if m.is_empty() || m.iter().any(|row| row.len() != m.len()) {
        return Err("inverse ROW...: a square matrix, a row an argument".to_string());
    }
    let inverse = math::matrix::inverse(&m).ok_or("singular")?;
    Ok(inverse.iter().map(|row| row.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")).collect())
}

/// glued.pl's default socket: $XDG_RUNTIME_DIR/glue/glue.sock, else
/// ~/.cache/glue/glue.sock.
fn default_socket() -> PathBuf {
    let base = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").expect("HOME")).join(".cache"));
    base.join("glue").join("glue.sock")
}

/// Its own socket at `path`, in a directory only its user can open, the
/// socket itself 0600, as glued.pl makes it.
fn listen(path: &Path) -> std::io::Result<UnixListener> {
    let dir = path.parent().expect("a socket in a directory");
    fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    if fs::symlink_metadata(path).is_ok() { fs::remove_file(path)? }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn main() {
    let arg = env::args().nth(1);
    let launchd = arg.as_deref() == Some("--launchd");
    let (listener, socket) = if launchd {
        // launchd's listening socket, standard input (inetd's "wait" mode).
        (unsafe { UnixListener::from_raw_fd(0) }, None)
    } else {
        let path = arg.map(PathBuf::from).unwrap_or_else(default_socket);
        let listener = listen(&path).unwrap_or_else(|e| { eprintln!("glued: {}: {e}", path.display()); process::exit(1) });
        (listener, Some(path))
    };
    // lib's Perl modules: GLUE_PERL, else this checkout's equities/perl.
    let inc = env::var_os("GLUE_PERL")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../equities/perl"));
    let perl = perl::Perl::spawn(&inc, &["Glue"]).unwrap_or_else(|e| { eprintln!("glued: Perl: {e}"); process::exit(1) });
    eprintln!("glued: listening on {}", socket.as_deref().map(|p| p.display().to_string()).unwrap_or("launchd".into()));

    // Under launchd, a process idle for IDLE seconds exits; launchd starts
    // another on the next connection.
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.store(now(), Ordering::Relaxed);
    if launchd {
        thread::spawn(|| loop {
            thread::sleep(Duration::from_secs(60));
            if now().saturating_sub(LAST.load(Ordering::Relaxed)) >= IDLE { process::exit(0) }
        });
    }

    for client in listener.incoming() {
        let Ok(mut client) = client else { continue };
        LAST.store(now(), Ordering::Relaxed);
        let mut request = String::new();
        if BufReader::new(&client).read_line(&mut request).unwrap_or(0) == 0 { continue }
        if request.trim_end_matches(['\r', '\n']) == "quit" {
            let _ = client.write_all(b".\n");
            break;
        }
        let _ = client.write_all(answer(&request, &perl).as_bytes());
    }
    // launchd's socket is launchd's to keep.
    if let Some(path) = socket { let _ = fs::remove_file(path); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perl() -> perl::Perl {
        perl::Perl::spawn(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../equities/perl"), &["Glue"]).unwrap()
    }

    #[test]
    fn inverse_in_rust() {
        let p = perl();
        assert_eq!(answer("inverse\t2 0\t0 4\n", &p), "0.5 0\n0 0.25\n.\n");
        assert_eq!(answer("inverse\t1 2\t2 4", &p), "-ERR singular\n");
        assert_eq!(answer("inverse\t1 2", &p), "-ERR inverse ROW...: a square matrix, a row an argument\n");
        assert_eq!(answer("inverse\t1 x\t0 1", &p), "-ERR not a number: x\n");
    }

    #[test]
    fn the_rest_in_perl() {
        let p = perl();
        assert_eq!(answer("ping", &p), "pong\n.\n");
        assert!(answer("patterns", &p).lines().any(|l| l.starts_with("item\t")));
        assert_eq!(answer("bogus\targ", &p), "-ERR no operation bogus\n");
    }
}
