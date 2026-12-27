//! A2UI windows and thread-local headless MCP sessions via ABI 1.
use serde_json::{Value, json};
use std::{marker::PhantomData, rc::Rc, slice};

unsafe extern "C" {
    fn riteui_abi_version() -> u32;
    fn riteui_run_surface(
        bytes: *const u8,
        size: usize,
        width: u32,
        height: u32,
        mcp_stdio: u32,
    ) -> i32;
    fn riteui_session_new(width: u32, height: u32) -> u64;
    fn riteui_session_request(
        handle: u64,
        bytes: *const u8,
        size: usize,
        reply: extern "C" fn(usize, *const u8, usize),
        context: usize,
    ) -> i32;
    fn riteui_release(handle: u64) -> i32;
}

/// Run a catalog document defining surface `main` until the window closes.
/// Call on the main thread. Enable MCP only for trusted stdin/stdout peers.
pub fn run_surface(messages: &str, width: u32, height: u32, mcp_stdio: bool) -> Result<(), String> {
    // SAFETY: the borrowed string remains valid for this synchronous call.
    let status = unsafe {
        riteui_run_surface(
            messages.as_ptr(),
            messages.len(),
            width,
            height,
            mcp_stdio.into(),
        )
    };
    match status {
        0 => Ok(()),
        2 => Err("Check surface main, component references and window size".into()),
        code => Err(format!("RiteUI window status {code}")),
    }
}

/// Each call is synchronous. A session stays on its creating thread.
pub struct Session(u64, PhantomData<Rc<()>>);

extern "C" fn copy_reply(context: usize, bytes: *const u8, size: usize) {
    // SAFETY: request lends a live, exclusive Vec until the synchronous callback returns.
    unsafe {
        let out = &mut *(context as *mut Vec<u8>);
        out.extend_from_slice(slice::from_raw_parts(bytes, size));
    }
}

impl Session {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        // SAFETY: ABI check and allocation use only scalars.
        if unsafe { riteui_abi_version() } != 1 {
            return Err("Install the RiteUI ABI 1 session library".into());
        }
        // SAFETY: The engine validates both dimensions and returns zero on failure.
        let handle = unsafe { riteui_session_new(width, height) };
        if handle == 0 {
            return Err("Cannot create surface. Use dimensions in 1..=8192".into());
        }
        Ok(Self(handle, PhantomData))
    }

    /// The normal MCP tool result includes isError, content and structuredContent.
    /// Transport and JSON-RPC errors return Err. Keep tool errors for their repair hints.
    pub fn call(&mut self, name: &str, arguments: Value) -> Result<Value, String> {
        let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                             "params":{"name":name,"arguments":arguments}})
        .to_string();
        let mut bytes = Vec::<u8>::new();
        // SAFETY: Both buffers remain live and unmodified by the caller during dispatch.
        let status = unsafe {
            riteui_session_request(
                self.0,
                request.as_ptr(),
                request.len(),
                copy_reply,
                (&raw mut bytes) as usize,
            )
        };
        if status != 0 {
            return Err(format!("RiteUI transport status {status}"));
        }
        let mut response: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if response["id"] != 1 || response["result"].is_null() {
            return Err(response.to_string());
        }
        Ok(response["result"].take())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: A Session is the sole owner and cannot move to another thread.
        unsafe { riteui_release(self.0) };
    }
}
