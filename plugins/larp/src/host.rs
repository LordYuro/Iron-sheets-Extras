use crate::json;

#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod abi {
    #[link(wasm_import_module = "iron")]
    unsafe extern "C" {
        fn args(ptr: *mut u8);
        fn reply(ptr: *const u8, len: usize);
        fn host(ptr: *const u8, len: usize) -> i32;
    }

    pub fn read_args(buf: &mut [u8]) {
        unsafe { args(buf.as_mut_ptr()) };
    }

    pub fn write_reply(out: &[u8]) {
        unsafe { reply(out.as_ptr(), out.len()) };
    }

    pub fn host_req(req: &[u8]) -> i32 {
        unsafe { host(req.as_ptr(), req.len()) }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod abi {
    pub fn read_args(_buf: &mut [u8]) {}
    pub fn write_reply(_out: &[u8]) {}
    pub fn host_req(_req: &[u8]) -> i32 {
        -3
    }
}

pub fn fetch(len: usize) -> String {
    let mut buf = vec![0u8; len];
    abi::read_args(&mut buf);
    String::from_utf8(buf).unwrap_or_default()
}

pub fn write_reply(out: &str) {
    abi::write_reply(out.as_bytes());
}

pub fn request(req: &str) -> Option<String> {
    let n = abi::host_req(req.as_bytes());
    usize::try_from(n).ok().map(fetch)
}

pub fn log(text: &str) {
    let req = format!(r#"{{"type":"log","text":{}}}"#, json::quote(text));
    let _ = request(&req);
}

pub fn load_state() -> Option<String> {
    let raw = request(r#"{"type":"load_state"}"#)?;
    Some(json::unquote_json_string(&raw))
}

pub fn save_state(data: &str) -> bool {
    let req = format!(r#"{{"type":"save_state","data":{}}}"#, json::quote(data));
    request(&req).is_some()
}

pub fn clock() -> Option<String> {
    request(r#"{"type":"clock"}"#)
}

pub fn get_theme() -> Option<String> {
    request(r#"{"type":"get_theme"}"#)
}

pub fn editor_state() -> Option<String> {
    request(r#"{"type":"editor_state"}"#)
}

pub fn workspace_graph() -> Option<String> {
    request(r#"{"type":"workspace_graph"}"#)
}
