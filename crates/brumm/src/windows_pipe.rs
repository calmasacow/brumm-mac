//! Per-user local IPC. A random pipe name is published in the user's private app data.
use crate::{config, engine};
use std::path::PathBuf;
use std::{fs, io};
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};
pub type Server = NamedPipeServer;
pub struct Listener {
    next: Server,
    name: String,
    _lock: fs::File,
}
fn endpoint() -> PathBuf {
    config::cache_dir().join("daemon.pipe")
}
fn create(name: &str, first: bool) -> io::Result<Server> {
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::{
            Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SECURITY_ATTRIBUTES,
        },
    };
    // Owner-only, including creation of additional instances. Reject network clients.
    let sddl: Vec<u16> = "D:P(A;;GA;;;OW)".encode_utf16().chain(Some(0)).collect();
    let mut descriptor = std::ptr::null_mut();
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            std::ptr::null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let mut sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let result = ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .create_with_security_attributes_raw(name, (&raw mut sa).cast());
        LocalFree(descriptor);
        result
    }
}
impl Listener {
    pub fn bind() -> io::Result<Self> {
        fs::create_dir_all(config::cache_dir())?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(endpoint().with_extension("lock"))?;
        lock.try_lock().map_err(io::Error::from)?;
        let name = format!(r"\\.\pipe\brumm-{}", engine::random_hex(24));
        let next = create(&name, true)?;
        config::write_private(&endpoint(), name.as_bytes())?;
        Ok(Self {
            name,
            next,
            _lock: lock,
        })
    }
    pub async fn accept(&mut self) -> io::Result<(Server, ())> {
        self.next.connect().await?;
        let next = create(&self.name, false)?;
        Ok((std::mem::replace(&mut self.next, next), ()))
    }
}
pub fn connect() -> io::Result<NamedPipeClient> {
    let name = fs::read_to_string(endpoint())?;
    let id = name.strip_prefix(r"\\.\pipe\brumm-").unwrap_or("");
    if id.len() != 48 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::Error::other("invalid brumm pipe name"));
    }
    ClientOptions::new().open(name)
}

#[tokio::test]
async fn private_pipe_round_trip() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let name = format!(r"\\.\pipe\brumm-test-{}", engine::random_hex(24));
    let mut server = create(&name, true).unwrap();
    assert!(create(&name, true).is_err());
    let mut client = ClientOptions::new().open(&name).unwrap();
    server.connect().await.unwrap();
    client.write_all(b"brumm").await.unwrap();
    let mut message = [0; 5];
    server.read_exact(&mut message).await.unwrap();
    assert_eq!(&message, b"brumm");
}
