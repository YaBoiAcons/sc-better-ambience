//! Lets the settings app talk to the service.

use std::{ffi::c_void, io, ptr};

use ambience_core::ipc::{self, Request, Status};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    sync::{mpsc, oneshot},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::{
        Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1},
        PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES,
    },
};

/// A request and where its answer goes.
pub type Call = (Request, oneshot::Sender<Status>);

/// Full access for the owner, which is the current user, and for nobody else.
const OWNER_ONLY: &str = "D:P(A;;GA;;;OW)";

/// Starts to listen. Fails when the service already runs, because only one process can own the
/// pipe.
pub fn listen(calls: mpsc::Sender<Call>) -> io::Result<()> {
    let mut server = open(true)?;
    tokio::spawn(async move {
        loop {
            if server.connect().await.is_err() {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
            // The next client must find an open pipe while this one is served.
            let next = loop {
                match open(false) {
                    Ok(next) => break next,
                    Err(_) => tokio::time::sleep(std::time::Duration::from_secs(1)).await,
                }
            };
            let client = std::mem::replace(&mut server, next);
            let calls = calls.clone();
            tokio::spawn(async move {
                let _ = serve(client, calls).await;
            });
        }
    });
    Ok(())
}

async fn serve(client: NamedPipeServer, calls: mpsc::Sender<Call>) -> io::Result<()> {
    let mut client = BufReader::new(client);
    loop {
        let mut line = String::new();
        let length = (&mut client).take(ipc::MAX_REQUEST_BYTES).read_line(&mut line).await?;
        if length == 0 || !line.ends_with('\n') {
            return Ok(());
        }
        let request = serde_json::from_str(&line)?;
        let (sender, answer) = oneshot::channel();
        calls.send((request, sender)).await.map_err(io::Error::other)?;
        let mut answer = serde_json::to_vec(&answer.await.map_err(io::Error::other)?)?;
        answer.push(b'\n');
        client.write_all(&answer).await?;
        client.flush().await?;
    }
}

fn open(first: bool) -> io::Result<NamedPipeServer> {
    let descriptor = Descriptor::parse(OWNER_ONLY)?;
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: 0,
    };
    let attributes: *mut c_void = ptr::from_mut(&mut attributes).cast();
    // SAFETY: the attributes and their descriptor live until the call returns.
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .create_with_security_attributes_raw(ipc::pipe_name(), attributes)
    }
}

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Descriptor {
    fn parse(text: &str) -> io::Result<Self> {
        let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let mut descriptor = ptr::null_mut();
        // SAFETY: `text` ends with a zero and `descriptor` receives a buffer that `drop` frees.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                text.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        };
        if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(Self(descriptor)) }
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: Windows allocated the descriptor and it is freed once.
        unsafe {
            LocalFree(self.0.cast());
        }
    }
}
