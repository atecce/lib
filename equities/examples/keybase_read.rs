//! Reads a KBFS file through a Keybase service's socket, logged in with a
//! paper key for this session only: what the apps do through the Keybase
//! library, on a Mac.
//!
//!     keybase_read SOCKET USERNAME PATH < paper-key > file
//!
//! SOCKET is the service's keybased.sock; the paper key comes on standard
//! input (never an argument, which others can list), the file's bytes go to
//! standard output.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use equities::keybase::{Keybase, KeybaseError, KeybaseTransport};

struct Socket(Mutex<UnixStream>, Mutex<UnixStream>);

#[async_trait::async_trait]
impl KeybaseTransport for Socket {
    async fn write(&self, bytes: Vec<u8>) -> Result<(), KeybaseError> {
        self.0.lock().unwrap().write_all(&bytes).map_err(|e| KeybaseError::Transport { message: e.to_string() })
    }

    async fn read(&self) -> Result<Vec<u8>, KeybaseError> {
        let mut buf = vec![0; 64 * 1024];
        let n = self.1.lock().unwrap().read(&mut buf).map_err(|e| KeybaseError::Transport { message: e.to_string() })?;
        if n == 0 { return Err(KeybaseError::Transport { message: "the service closed the connection".into() }) }
        buf.truncate(n);
        Ok(buf)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, socket, username, path] = &args[..] else { return Err("usage: keybase_read SOCKET USERNAME PATH < paper-key".into()) };
    let mut paper_key = String::new();
    std::io::stdin().read_to_string(&mut paper_key)?;
    let stream = UnixStream::connect(socket)?;
    let kb = Keybase::new(Arc::new(Socket(Mutex::new(stream.try_clone()?), Mutex::new(stream))));
    futures::executor::block_on(async {
        kb.login_oneshot(username.clone(), paper_key.trim().to_string()).await?;
        eprintln!("logged in as {}", username);
        let data = kb.read_file(path.clone()).await?;
        std::io::stdout().write_all(&data)?;
        eprintln!("read {}", path);
        Ok(())
    })
}
