//! Store watcher: one thread blocked in the kernel queue (kqueue on macOS, inotify on Linux).
//! An event only wakes a check of the store's write position; a signal needs a newer write
//! (RG-ST35-2.4, 4.1; archi 3.4). The thread holds one connection for its whole life, so the
//! server's own reads never create or delete `-wal`/`-shm` and cannot signal themselves.

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use arbitre_core::{Position, Store};
use arbitre_sqlite::SqliteStore;

use super::changes::Changes;
use crate::store;

/// Events of one burst are coalesced by waiting this long after the first.
const COALESCE: Duration = Duration::from_millis(100);

#[cfg(target_os = "linux")]
use inotify::Events;
#[cfg(target_os = "macos")]
use kqueue::Events;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
use unsupported::Events;

/// Sets the watch up and starts the thread; `Err` when the watch cannot be set (the caller
/// logs once and answers `/api/changes` with 503). `alive` turns false if the thread ends.
pub fn spawn(
    path: &Path,
    changes: Arc<Mutex<Changes>>,
    alive: Arc<AtomicBool>,
) -> Result<(), String> {
    let dir = path.parent().ok_or("the store has no directory")?;
    let mut events = Events::open(dir, path).map_err(|e| format!("watch setup failed: {e}"))?;
    let mut db = Db::open(path).map_err(|e| format!("cannot read the store: {e}"))?;
    let path = path.to_path_buf();
    std::thread::Builder::new()
        .name("watch".into())
        .spawn(move || {
            while events.wait().is_ok() {
                std::thread::sleep(COALESCE);
                if db.newer(&path) {
                    changes
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .bump_and_answer();
                }
            }
            alive.store(false, Ordering::Relaxed);
            eprintln!("the store watcher stopped; pages will not be told of changes");
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// The connection and the last position seen through it.
struct Db {
    conn: Option<(SqliteStore, (u64, u64))>,
    last: Position,
}

fn identity(path: &Path) -> Option<(u64, u64)> {
    std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

impl Db {
    // ponytail: the start-up read takes the whole journal; a head-position query in the
    // adapter if a measure on a real store asks for it (plan P-19, G-5).
    fn open(path: &Path) -> Result<Db, String> {
        let mut db = Db {
            conn: None,
            last: Position::START,
        };
        db.reopen(path).map_err(|e| e.message().to_string())?;
        db.newer(path);
        Ok(db)
    }

    fn reopen(&mut self, path: &Path) -> Result<(), arbitre_core::ActionError> {
        self.conn = match (store::open_existing(path)?, identity(path)) {
            (Some(s), Some(id)) => Some((s, id)),
            _ => None,
        };
        Ok(())
    }

    /// True if a write newer than the last seen one is in the store; a replaced or deleted
    /// file is followed (new connection) or ignored (absent).
    fn newer(&mut self, path: &Path) -> bool {
        if self.conn.as_ref().map(|c| c.1) != identity(path) && self.reopen(path).is_err() {
            return false;
        }
        let Some((s, _)) = &self.conn else {
            return false;
        };
        let Ok(Ok(writes)) = store::block_on(s.writes_since(self.last)) else {
            return false;
        };
        match writes.last() {
            Some((p, _)) if *p > self.last => {
                self.last = *p;
                true
            }
            _ => false,
        }
    }
}

#[cfg(target_os = "linux")]
mod inotify {
    use super::*;

    pub struct Events {
        fd: libc::c_int,
        names: [std::ffi::OsString; 2],
    }

    impl Events {
        pub fn open(dir: &Path, db: &Path) -> io::Result<Events> {
            let name = db.file_name().ok_or(io::ErrorKind::InvalidInput)?;
            let mut wal = name.to_os_string();
            wal.push("-wal");
            let c = std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(dir.as_os_str()))
                .map_err(|_| io::ErrorKind::InvalidInput)?;
            // SAFETY: plain libc calls; `c` outlives the call.
            unsafe {
                let fd = libc::inotify_init1(libc::IN_CLOEXEC);
                if fd < 0 {
                    return Err(io::Error::last_os_error());
                }
                let mask = libc::IN_MODIFY
                    | libc::IN_CLOSE_WRITE
                    | libc::IN_CREATE
                    | libc::IN_DELETE
                    | libc::IN_MOVED_FROM
                    | libc::IN_MOVED_TO;
                if libc::inotify_add_watch(fd, c.as_ptr(), mask) < 0 {
                    let e = io::Error::last_os_error();
                    libc::close(fd);
                    return Err(e);
                }
                Ok(Events {
                    fd,
                    names: [name.to_os_string(), wal],
                })
            }
        }

        /// Blocks until an event names the store file or its `-wal`.
        pub fn wait(&mut self) -> io::Result<()> {
            let mut buf = [0u8; 4096];
            loop {
                // SAFETY: `buf` is valid for `buf.len()` bytes.
                let n = unsafe { libc::read(self.fd, buf.as_mut_ptr().cast(), buf.len()) };
                if n < 0 {
                    let e = io::Error::last_os_error();
                    if e.kind() == io::ErrorKind::Interrupted {
                        continue;
                    }
                    return Err(e);
                }
                let (mut at, n) = (0usize, n as usize);
                while at + 16 <= n {
                    let len =
                        u32::from_ne_bytes(buf[at + 12..at + 16].try_into().unwrap()) as usize;
                    let raw = &buf[at + 16..(at + 16 + len).min(n)];
                    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
                    let name =
                        <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(&raw[..end]);
                    if self.names.iter().any(|x| x.as_os_str() == name) {
                        return Ok(());
                    }
                    at += 16 + len;
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod kqueue {
    use std::fs::File;
    use std::os::fd::AsRawFd;
    use std::path::PathBuf;

    use super::*;

    pub struct Events {
        kq: libc::c_int,
        dir: PathBuf,
        files: [PathBuf; 2],
        /// Descriptors registered in the queue; closing one unregisters it.
        open: Vec<File>,
    }

    impl Events {
        pub fn open(dir: &Path, db: &Path) -> io::Result<Events> {
            // SAFETY: plain libc call.
            let kq = unsafe { libc::kqueue() };
            if kq < 0 {
                return Err(io::Error::last_os_error());
            }
            let mut wal = db.as_os_str().to_os_string();
            wal.push("-wal");
            let mut e = Events {
                kq,
                dir: dir.to_path_buf(),
                files: [db.to_path_buf(), PathBuf::from(wal)],
                open: Vec::new(),
            };
            e.arm()?;
            Ok(e)
        }

        /// Registers the directory (entries come and go) and the files that exist now.
        fn arm(&mut self) -> io::Result<()> {
            self.open.clear();
            let targets = std::iter::once(&self.dir).chain(&self.files);
            let flags = libc::NOTE_WRITE
                | libc::NOTE_EXTEND
                | libc::NOTE_DELETE
                | libc::NOTE_RENAME
                | libc::NOTE_LINK;
            for (i, p) in targets.enumerate() {
                let Ok(f) = File::open(p) else {
                    if i == 0 {
                        return Err(io::Error::other("cannot open the store directory"));
                    }
                    continue;
                };
                // SAFETY: zeroed kevent, then the documented fields; `kq` and fd are valid.
                let r = unsafe {
                    let mut k: libc::kevent = std::mem::zeroed();
                    k.ident = f.as_raw_fd() as libc::uintptr_t;
                    k.filter = libc::EVFILT_VNODE;
                    k.flags = libc::EV_ADD | libc::EV_CLEAR | libc::EV_ENABLE;
                    k.fflags = flags;
                    libc::kevent(self.kq, &k, 1, std::ptr::null_mut(), 0, std::ptr::null())
                };
                if r < 0 {
                    return Err(io::Error::last_os_error());
                }
                self.open.push(f);
            }
            Ok(())
        }

        /// Blocks until something happens to the directory or the files, then re-arms.
        pub fn wait(&mut self) -> io::Result<()> {
            loop {
                // SAFETY: one output slot; no timeout means block.
                let n = unsafe {
                    let mut out: libc::kevent = std::mem::zeroed();
                    libc::kevent(self.kq, std::ptr::null(), 0, &mut out, 1, std::ptr::null())
                };
                if n >= 0 {
                    return self.arm();
                }
                let e = io::Error::last_os_error();
                if e.kind() != io::ErrorKind::Interrupted {
                    return Err(e);
                }
            }
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod unsupported {
    use super::*;

    pub struct Events;

    impl Events {
        pub fn open(_: &Path, _: &Path) -> io::Result<Events> {
            Err(io::Error::other("no file watch on this system"))
        }

        pub fn wait(&mut self) -> io::Result<()> {
            Err(io::Error::other("no file watch on this system"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watch_that_cannot_be_set_up_is_an_error_not_a_silent_poll() {
        // matrix US-2 row 12
        let r = spawn(
            Path::new("/nonexistent-arbitre-dir/a.db"),
            Arc::default(),
            Arc::default(),
        );
        assert!(r.unwrap_err().contains("watch setup failed"));
    }
}
