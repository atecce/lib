//! Keybase, as a client of its service, in the service's own RPC (framed
//! msgpack): log in with a paper key without provisioning a device
//! (`loginOneshot`, which Keybase made for services), and read a file from
//! KBFS (SimpleFS). The apps keep their service credentials in a folder
//! shared with a service account, and read them this way.
//!
//! The bytes go through a [`KeybaseTransport`]: on the phone, the Keybase
//! library's in-process service (go/bind's `WriteArr`/`ReadArr`); on a Mac,
//! a service's socket.
//!
//! The wire: each frame is a msgpack integer (the length), then a msgpack
//! array: a call `[0, seq, method, [arg]]`, its reply `[1, seq, error,
//! result]` (error nil or `{code, desc, name}`), a notification `[2,
//! method, [arg]]`.

use std::sync::Arc;

use futures::lock::Mutex;
use rmpv::Value;

/// Why Keybase didn't answer.
#[derive(Debug, PartialEq, uniffi::Error)]
pub enum KeybaseError {
    /// The bytes couldn't go or come: the service is gone, the connection
    /// reset.
    Transport { message: String },
    /// The service answered with an error: a wrong paper key, no such file,
    /// no access.
    Service { code: i64, message: String },
    /// Bytes that aren't Keybase's RPC.
    Protocol { message: String },
}

impl std::fmt::Display for KeybaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            KeybaseError::Transport { message } => write!(f, "{}", message),
            KeybaseError::Service { code, message } => write!(f, "{} (code {})", message, code),
            KeybaseError::Protocol { message } => write!(f, "not Keybase's RPC: {}", message),
        }
    }
}

impl std::error::Error for KeybaseError {}

impl From<uniffi::UnexpectedUniFFICallbackError> for KeybaseError {
    fn from(e: uniffi::UnexpectedUniFFICallbackError) -> Self {
        KeybaseError::Transport { message: e.reason }
    }
}

/// The service's byte stream. Frames may arrive split or joined; a read
/// returns whatever came (empty if nothing yet).
#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait KeybaseTransport: Send + Sync {
    async fn write(&self, bytes: Vec<u8>) -> Result<(), KeybaseError>;
    async fn read(&self) -> Result<Vec<u8>, KeybaseError>;
}

/// A session with a Keybase service: one call at a time.
#[derive(uniffi::Object)]
pub struct Keybase {
    transport: Arc<dyn KeybaseTransport>,
    conn: Mutex<Conn>,
}

#[derive(Default)]
struct Conn {
    seq: u64,
    /// Bytes read and not yet a whole frame.
    pending: Vec<u8>,
}

/// How much of a file each read asks for.
const CHUNK: i64 = 64 * 1024;

#[uniffi::export]
impl Keybase {
    #[uniffi::constructor]
    pub fn new(transport: Arc<dyn KeybaseTransport>) -> Arc<Self> {
        Arc::new(Keybase { transport, conn: Mutex::new(Conn::default()) })
    }

    /// Logs in as `username` with one of its paper keys, for this session
    /// of the service only: no device is provisioned, nothing is kept. A
    /// service already logged in as `username` (it stays so while it runs)
    /// is left as it is.
    pub async fn login_oneshot(&self, username: String, paper_key: String) -> Result<(), KeybaseError> {
        // Not logged in is an error here, and only means: log in.
        if let Ok(session) = self.call("keybase.1.session.currentSession", map(vec![("sessionID", 0.into())])).await {
            if field(&session, "username").and_then(Value::as_str) == Some(username.as_str()) { return Ok(()) }
        }
        self.call("keybase.1.login.loginOneshot", map(vec![
            ("sessionID", 0.into()), ("username", username.into()), ("paperKey", paper_key.into()),
        ])).await.map(|_| ())
    }

    /// A file's bytes from KBFS: `/keybase/private/a,b/name/key`, or the
    /// same without `/keybase`.
    pub async fn read_file(&self, path: String) -> Result<Vec<u8>, KeybaseError> {
        let path = path.strip_prefix("/keybase").unwrap_or(&path).to_string();
        let op = self.call("keybase.1.SimpleFS.simpleFSMakeOpid", map(vec![])).await?;
        let dest = map(vec![("PathType", 1.into()), ("kbfs", map(vec![("path", path.into())]))]);
        // READ (0) | EXISTING (2): fail if it isn't there.
        self.call("keybase.1.SimpleFS.simpleFSOpen", map(vec![("opID", op.clone()), ("dest", dest), ("flags", 2.into())])).await?;
        let read = self.read_open(&op).await;
        let closed = self.call("keybase.1.SimpleFS.simpleFSClose", map(vec![("opID", op)])).await;
        let data = read?;
        closed?;
        Ok(data)
    }
}

impl Keybase {
    async fn read_open(&self, op: &Value) -> Result<Vec<u8>, KeybaseError> {
        let mut data = Vec::new();
        loop {
            let got = self.call("keybase.1.SimpleFS.simpleFSRead", map(vec![
                ("opID", op.clone()), ("offset", (data.len() as i64).into()), ("size", CHUNK.into()),
            ])).await?;
            let chunk = field(&got, "data").map_or(Ok(&[][..]), |d| match d {
                Value::Binary(b) => Ok(&b[..]),
                Value::Nil => Ok(&[][..]),
                other => Err(protocol(format!("file data {}", other))),
            })?;
            // No bytes: the end.
            if chunk.is_empty() { return Ok(data) }
            data.extend_from_slice(chunk);
        }
    }

    /// Calls `method` with `arg` and waits for its reply, answering
    /// anything the service asks meanwhile (a UI it would prompt) with an
    /// error, and passing over its notifications.
    async fn call(&self, method: &str, arg: Value) -> Result<Value, KeybaseError> {
        let mut conn = self.conn.lock().await;
        conn.seq += 1;
        let seq = conn.seq;
        self.transport.write(frame(&Value::Array(vec![0.into(), seq.into(), method.into(), Value::Array(vec![arg])]))).await?;
        loop {
            let message = match take_frame(&mut conn.pending)? {
                Some(m) => m,
                None => {
                    let more = self.transport.read().await?;
                    conn.pending.extend_from_slice(&more);
                    continue;
                }
            };
            let parts = message.as_array().ok_or_else(|| protocol(format!("a message {}", message)))?;
            match (parts.first().and_then(Value::as_u64), parts.get(1).and_then(Value::as_u64)) {
                (Some(1), Some(s)) if s == seq => {
                    return match parts.get(2) {
                        None | Some(Value::Nil) => Ok(parts.get(3).cloned().unwrap_or(Value::Nil)),
                        Some(e) => Err(KeybaseError::Service {
                            code: field(e, "code").and_then(Value::as_i64).unwrap_or(0),
                            message: field(e, "desc").and_then(Value::as_str).unwrap_or("an error").to_string(),
                        }),
                    };
                }
                (Some(0), Some(s)) => {
                    let refusal = map(vec![("code", 100.into()), ("desc", "not answered by this client".into()), ("name", "GENERIC".into())]);
                    self.transport.write(frame(&Value::Array(vec![1.into(), s.into(), refusal, Value::Nil]))).await?;
                }
                // A notification, or a reply to no call of ours.
                _ => {}
            }
        }
    }
}

fn protocol(message: String) -> KeybaseError {
    KeybaseError::Protocol { message }
}

fn map(entries: Vec<(&str, Value)>) -> Value {
    Value::Map(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn field<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_map()?.iter().find(|(k, _)| k.as_str() == Some(name)).map(|(_, v)| v)
}

/// A message as a frame: its length, then it.
fn frame(message: &Value) -> Vec<u8> {
    let mut body = Vec::new();
    rmpv::encode::write_value(&mut body, message).expect("writing to a Vec");
    let mut out = Vec::new();
    rmpv::encode::write_value(&mut out, &Value::from(body.len() as u64)).expect("writing to a Vec");
    out.extend_from_slice(&body);
    out
}

/// The first whole frame in `pending`, taken out of it; None until all its
/// bytes have come.
fn take_frame(pending: &mut Vec<u8>) -> Result<Option<Value>, KeybaseError> {
    let Some((length, header)) = frame_length(pending)? else { return Ok(None) };
    if pending.len() < header + length { return Ok(None) }
    let message = rmpv::decode::read_value(&mut &pending[header..header + length])
        .map_err(|e| protocol(e.to_string()))?;
    pending.drain(..header + length);
    Ok(Some(message))
}

/// The length a frame starts with (a msgpack integer, in whichever width
/// its writer chose) and how many bytes it took; None if not all here yet.
fn frame_length(b: &[u8]) -> Result<Option<(usize, usize)>, KeybaseError> {
    let Some(&marker) = b.first() else { return Ok(None) };
    let width = match marker {
        0x00..=0x7f => return Ok(Some((marker as usize, 1))),
        0xcc | 0xd0 => 1,
        0xcd | 0xd1 => 2,
        0xce | 0xd2 => 4,
        other => return Err(protocol(format!("a frame length marker 0x{:x}", other))),
    };
    if b.len() < 1 + width { return Ok(None) }
    let mut n: i64 = 0;
    for &byte in &b[1..1 + width] { n = n << 8 | byte as i64 }
    // The signed widths: their sign bit.
    if marker >= 0xd0 && b[1] & 0x80 != 0 { n -= 1 << (8 * width) }
    if n <= 0 { return Err(protocol(format!("a frame length {}", n))) }
    Ok(Some((n as usize, 1 + width)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;

    /// A service in memory: it answers each call from `answer`, and hands
    /// its bytes back a few at a time, as a socket might.
    struct Fake {
        answer: Box<dyn Fn(&str, &Value) -> Vec<Value> + Send + Sync>,
        out: StdMutex<Vec<u8>>,
        calls: StdMutex<Vec<(String, Value)>>,
        refusals: StdMutex<Vec<Value>>,
    }

    impl Fake {
        fn new(answer: impl Fn(&str, &Value) -> Vec<Value> + Send + Sync + 'static) -> Arc<Fake> {
            Arc::new(Fake { answer: Box::new(answer), out: StdMutex::new(vec![]), calls: StdMutex::new(vec![]), refusals: StdMutex::new(vec![]) })
        }
    }

    #[async_trait::async_trait]
    impl KeybaseTransport for Fake {
        async fn write(&self, bytes: Vec<u8>) -> Result<(), KeybaseError> {
            let mut pending = bytes;
            let message = take_frame(&mut pending)?.expect("a whole frame");
            assert!(pending.is_empty(), "one frame a write");
            let parts = message.as_array().unwrap().clone();
            if parts[0].as_u64() == Some(1) {
                self.refusals.lock().unwrap().push(parts[2].clone());
                return Ok(());
            }
            let (seq, method, arg) = (parts[1].clone(), parts[2].as_str().unwrap().to_string(), parts[3][0].clone());
            self.calls.lock().unwrap().push((method.clone(), arg.clone()));
            for reply in (self.answer)(&method, &arg) {
                // The reply to this call carries its seq; anything else
                // (a call of the service's, a notification) is as given.
                let reply = match reply {
                    Value::Array(mut a) if a[0].as_u64() == Some(1) && a[1].is_nil() => { a[1] = seq.clone(); Value::Array(a) }
                    other => other,
                };
                self.out.lock().unwrap().extend(frame(&reply));
            }
            Ok(())
        }

        async fn read(&self) -> Result<Vec<u8>, KeybaseError> {
            let mut out = self.out.lock().unwrap();
            if out.is_empty() { return Err(KeybaseError::Transport { message: "closed".into() }) }
            let n = out.len().min(3);
            Ok(out.drain(..n).collect())
        }
    }

    fn ok(result: Value) -> Value { Value::Array(vec![1.into(), Value::Nil, Value::Nil, result]) }

    #[test]
    fn logs_in_answering_the_services_own_calls() {
        let fake = Fake::new(|method, _| match method {
            "keybase.1.session.currentSession" => vec![Value::Array(vec![1.into(), Value::Nil,
                map(vec![("code", 201.into()), ("desc", "no session".into()), ("name", "BADSESSION".into())]), Value::Nil])],
            "keybase.1.login.loginOneshot" => vec![
                Value::Array(vec![2.into(), "keybase.1.NotifySession.loggedIn".into(), Value::Array(vec![])]),
                Value::Array(vec![0.into(), 7.into(), "keybase.1.secretUi.getPassphrase".into(), Value::Array(vec![])]),
                ok(Value::Nil),
            ],
            m => panic!("{}", m),
        });
        let kb = Keybase::new(fake.clone());
        futures::executor::block_on(kb.login_oneshot("atec_secretary".into(), "some words".into())).unwrap();
        let calls = fake.calls.lock().unwrap();
        assert_eq!(field(&calls[1].1, "username").and_then(Value::as_str), Some("atec_secretary"));
        assert_eq!(field(&calls[1].1, "paperKey").and_then(Value::as_str), Some("some words"));
        assert_eq!(field(&fake.refusals.lock().unwrap()[0], "code").and_then(Value::as_i64), Some(100));
    }

    #[test]
    fn already_logged_in_as_the_user_is_done() {
        let fake = Fake::new(|method, _| match method {
            "keybase.1.session.currentSession" => vec![ok(map(vec![("username", "atec_secretary".into())]))],
            m => panic!("{}", m),
        });
        let kb = Keybase::new(fake.clone());
        futures::executor::block_on(kb.login_oneshot("atec_secretary".into(), "some words".into())).unwrap();
        assert_eq!(fake.calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn reads_a_file_in_chunks_and_closes_it() {
        let content: Vec<u8> = (0..150_000u32).map(|i| (i % 251) as u8).collect();
        let served = content.clone();
        let fake = Fake::new(move |method, arg| match method {
            "keybase.1.SimpleFS.simpleFSMakeOpid" => vec![ok(Value::Binary(vec![9; 16]))],
            "keybase.1.SimpleFS.simpleFSOpen" => {
                assert_eq!(field(arg, "flags").and_then(Value::as_u64), Some(2));
                let kbfs = field(field(arg, "dest").unwrap(), "kbfs").unwrap();
                assert_eq!(field(kbfs, "path").and_then(Value::as_str), Some("/private/atec,atec_secretary/tiingo/key"));
                vec![ok(Value::Nil)]
            }
            "keybase.1.SimpleFS.simpleFSRead" => {
                assert_eq!(field(arg, "opID"), Some(&Value::Binary(vec![9; 16])));
                let offset = field(arg, "offset").and_then(Value::as_u64).unwrap() as usize;
                let size = field(arg, "size").and_then(Value::as_u64).unwrap() as usize;
                let end = served.len().min(offset + size);
                vec![ok(map(vec![("data", Value::Binary(served[offset.min(end)..end].to_vec())), ("progress", (end as u64).into())]))]
            }
            "keybase.1.SimpleFS.simpleFSClose" => vec![ok(Value::Nil)],
            m => panic!("{}", m),
        });
        let kb = Keybase::new(fake.clone());
        let got = futures::executor::block_on(kb.read_file("/keybase/private/atec,atec_secretary/tiingo/key".into())).unwrap();
        assert_eq!(got, content);
        let methods: Vec<String> = fake.calls.lock().unwrap().iter().map(|c| c.0.clone()).collect();
        assert_eq!(methods.first().map(String::as_str), Some("keybase.1.SimpleFS.simpleFSMakeOpid"));
        assert_eq!(methods.last().map(String::as_str), Some("keybase.1.SimpleFS.simpleFSClose"));
        assert_eq!(methods.iter().filter(|m| m.ends_with("simpleFSRead")).count(), 4);   // 64k, 64k, 21k, none
    }

    #[test]
    fn a_service_error_is_its_code_and_description_and_the_file_is_closed() {
        let fake = Fake::new(|method, _| match method {
            "keybase.1.SimpleFS.simpleFSMakeOpid" => vec![ok(Value::Binary(vec![1; 16]))],
            "keybase.1.SimpleFS.simpleFSOpen" => vec![ok(Value::Nil)],
            "keybase.1.SimpleFS.simpleFSRead" => vec![Value::Array(vec![1.into(), Value::Nil,
                map(vec![("code", 5104.into()), ("desc", "no access to this file or folder".into()), ("name", "SC_NO_ACCESS".into())]), Value::Nil])],
            "keybase.1.SimpleFS.simpleFSClose" => vec![ok(Value::Nil)],
            m => panic!("{}", m),
        });
        let kb = Keybase::new(fake.clone());
        let got = futures::executor::block_on(kb.read_file("/private/atec/etc/tiingo/key".into()));
        assert_eq!(got, Err(KeybaseError::Service { code: 5104, message: "no access to this file or folder".into() }));
        assert!(fake.calls.lock().unwrap().last().unwrap().0.ends_with("simpleFSClose"));
    }

    #[test]
    fn frame_lengths_in_every_width() {
        assert_eq!(frame_length(&[0x05]).unwrap(), Some((5, 1)));
        assert_eq!(frame_length(&[0xcd, 0x01, 0x00]).unwrap(), Some((256, 3)));
        assert_eq!(frame_length(&[0xd1, 0x01, 0x00]).unwrap(), Some((256, 3)));
        assert_eq!(frame_length(&[0xce, 0, 1, 0, 0]).unwrap(), Some((65536, 5)));
        assert_eq!(frame_length(&[0xce, 0, 1]).unwrap(), None);
        assert!(frame_length(&[0xd0, 0xff]).is_err());   // -1
        assert!(frame_length(&[0xa0]).is_err());
    }
}
