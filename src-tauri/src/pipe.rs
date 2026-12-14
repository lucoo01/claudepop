//! Framed IPC over a local socket.
//!
//! Why not newline-delimited JSON: several Claude Code sessions (and parallel
//! subagents) fire hooks at the same moment. With bare JSONL those writers
//! interleave inside one stream and the reader cannot recover the message
//! boundary. Every message is therefore written as
//! `[u32 LE length][UTF-8 JSON payload]`.
//!
//! `interprocess::local_socket` maps to a named pipe on Windows and a Unix
//! domain socket elsewhere, and guarantees it adds no framing of its own — the
//! bytes we write are the bytes the peer reads.

use std::io::{self, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{
    ConnectOptions, GenericNamespaced, ListenerOptions, ToNsName,
};
use serde::de::DeserializeOwned;
use serde::Serialize;

pub const SOCKET_NAME: &str = "claudepop-v1";

/// Longest accepted frame. A hook payload is a few KB; 8 MiB is a hard stop
/// against a wedged or hostile peer claiming a huge length.
const MAX_FRAME: usize = 8 * 1024 * 1024;

fn socket_name() -> io::Result<interprocess::local_socket::Name<'static>> {
    SOCKET_NAME
        .to_ns_name::<GenericNamespaced>()
        .map(|n| n.into_owned())
}

pub fn write_frame<W: Write>(w: &mut W, payload: &[u8]) -> io::Result<()> {
    if payload.len() > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "frame too large"));
    }
    w.write_all(&(payload.len() as u32).to_le_bytes())?;
    w.write_all(payload)?;
    w.flush()
}

pub fn read_frame<R: Read>(r: &mut R) -> io::Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    r.read_exact(&mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "frame too large"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    Ok(buf)
}

/// Deliver one message. Fails fast when no daemon is listening.
///
/// The connect runs on a worker thread with a hard deadline: a wedged daemon
/// must never add latency to Claude's turn. A leaked thread is irrelevant —
/// the hook process exits immediately after this call.
pub fn send<T: Serialize>(msg: &T, timeout: Duration) -> io::Result<()> {
    let payload = serde_json::to_vec(msg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| -> io::Result<()> {
            let name = socket_name()?;
            let mut stream = ConnectOptions::new().name(name).connect_sync()?;
            write_frame(&mut stream, &payload)
        })();
        let _ = tx.send(result);
    });
    match rx.recv_timeout(timeout) {
        Ok(r) => r,
        Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "connect timed out")),
    }
}

/// Blocking accept loop. `on_message` gets the decoded payload and may return a
/// reply, which is written back on the same connection.
///
/// Returning an error from the listener itself ends the loop.
/// Blocking accept loop. `on_message` gets the decoded payload.
///
/// The protocol is **one-way by design**: the hook writes a frame and exits, so
/// by the time the daemon has rendered a card the client socket is already
/// gone. Writing a reply would therefore always race a closed pipe (Windows
/// reports ERROR_NO_DATA / os error 232). Acknowledgement is unnecessary — the
/// hook's contract is "delivered or spooled", and it learns that from the send
/// succeeding or failing.
///
/// Returning an error ends the loop.
pub fn serve<M, F>(on_message: F) -> io::Result<()>
where
    M: DeserializeOwned,
    F: FnMut(M) + Send,
{
    let mut on_message = on_message;
    let name = socket_name()?;
    // Blocking accept. On Windows a named-pipe listener also needs accept() to
    // be reached promptly (a client that connects and disconnects before accept
    // leaves a dead instance that blocks new ones), which a blocking loop
    // satisfies naturally: it returns as soon as anyone connects.
    let listener = ListenerOptions::new().name(name).create_sync()?;

    loop {
        let mut stream = match listener.accept() {
            Ok(s) => s,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                crate::logline!("pipe: accept failed: {e}");
                return Err(e);
            }
        };

        match read_frame(&mut stream) {
            Ok(bytes) => match serde_json::from_slice::<M>(&bytes) {
                Ok(msg) => on_message(msg),
                Err(e) => {
                    // A parse failure means framing and parser disagree —
                    // worth surfacing, never silence.
                    crate::logline!("pipe: decode failed ({} bytes): {e}", bytes.len());
                }
            },
            Err(e) => {
                // A client that vanished mid-write is normal, not an error.
                crate::logline!("pipe: read failed: {e}");
            }
        }
    }
}

/// True when a daemon is already listening. Used as the single-instance lock:
/// no extra plugin, no separate mutex.
pub fn is_running() -> bool {
    let Ok(name) = socket_name() else {
        return false;
    };
    ConnectOptions::new().name(name).connect_sync().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"{\"a\":1}").unwrap();
        let mut cursor = io::Cursor::new(buf);
        assert_eq!(read_frame(&mut cursor).unwrap(), b"{\"a\":1}");
    }

    #[test]
    fn oversized_length_is_rejected_without_allocating() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&u32::MAX.to_le_bytes());
        let mut cursor = io::Cursor::new(buf);
        assert!(read_frame(&mut cursor).is_err());
    }

    /// A stream hands us bytes in arbitrary-sized chunks. Framing must recover
    /// every message exactly, whatever the chunk boundaries are.
    #[test]
    fn arbitrary_chunk_boundaries_do_not_tear_messages() {
        let mut buf = Vec::new();
        for i in 0..200u32 {
            write_frame(&mut buf, format!("{{\"i\":{i}}}").as_bytes()).unwrap();
        }

        for chunk_size in [1usize, 3, 7, 13, 64, 4096] {
            let mut reader = ChunkedReader::new(&buf, chunk_size);
            for i in 0..200u32 {
                let frame = read_frame(&mut reader)
                    .unwrap_or_else(|e| panic!("chunk={chunk_size} msg={i}: {e}"));
                let v: serde_json::Value = serde_json::from_slice(&frame).unwrap();
                assert_eq!(v["i"], i);
            }
            assert!(read_frame(&mut reader).is_err(), "stream must be exhausted");
        }
    }

    /// A short read must be reported, never silently truncated into a valid
    /// message.
    #[test]
    fn truncated_frame_is_an_error() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"{\"a\":12345}").unwrap();
        buf.truncate(buf.len() - 3);
        let mut cursor = io::Cursor::new(buf);
        assert_eq!(
            read_frame(&mut cursor).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    /// End-to-end through a real local socket with many concurrent clients:
    /// each connection is private, so the server must see every message intact
    /// and exactly once.
    #[test]
    fn many_concurrent_clients_all_arrive_intact() {
        use std::collections::HashSet;

        const CLIENTS: usize = 20;
        const PER_CLIENT: usize = 5;

        // A per-test socket name avoids clashing with a daemon on this machine.
        let name = format!("claudepop-test-{}", std::process::id());
        let listener = ListenerOptions::new()
            .name(name.as_str().to_ns_name::<GenericNamespaced>().unwrap())
            .create_sync()
            .expect("bind test socket");

        let server = std::thread::spawn(move || {
            let seen = std::sync::Arc::new(std::sync::Mutex::new(HashSet::new()));
            let mut readers = Vec::new();
            // Accept and read each connection as it arrives. Holding all 20
            // accepted streams unread made this test intermittently deadlock
            // on Windows named pipes.
            for _ in 0..CLIENTS {
                let mut s = listener.accept().expect("accept");
                let seen = std::sync::Arc::clone(&seen);
                readers.push(std::thread::spawn(move || {
                    while let Ok(frame) = read_frame(&mut s) {
                        let v: serde_json::Value = serde_json::from_slice(&frame).unwrap();
                        let key = format!("{}-{}", v["c"], v["i"]);
                        assert!(
                            seen.lock().unwrap().insert(key),
                            "duplicate or torn message"
                        );
                    }
                }));
            }
            for r in readers {
                r.join().unwrap();
            }
            std::sync::Arc::try_unwrap(seen)
                .unwrap()
                .into_inner()
                .unwrap()
        });

        let clients: Vec<_> = (0..CLIENTS)
            .map(|c| {
                let name = name.clone();
                std::thread::spawn(move || {
                    let n = name.as_str().to_ns_name::<GenericNamespaced>().unwrap();
                    let mut s = ConnectOptions::new().name(n).connect_sync().unwrap();
                    for i in 0..PER_CLIENT {
                        write_frame(&mut s, format!("{{\"c\":{c},\"i\":{i}}}").as_bytes())
                            .unwrap();
                    }
                })
            })
            .collect();

        for c in clients {
            c.join().unwrap();
        }
        let seen = server.join().unwrap();
        assert_eq!(seen.len(), CLIENTS * PER_CLIENT);
    }

    /// Serves bytes in fixed-size chunks so partial reads are exercised on
    /// every platform, not only when the OS happens to split them.
    struct ChunkedReader<'a> {
        data: &'a [u8],
        pos: usize,
        chunk: usize,
    }

    impl<'a> ChunkedReader<'a> {
        fn new(data: &'a [u8], chunk: usize) -> Self {
            Self { data, pos: 0, chunk }
        }
    }

    impl Read for ChunkedReader<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = self
                .chunk
                .min(out.len())
                .min(self.data.len() - self.pos);
            out[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }
}
