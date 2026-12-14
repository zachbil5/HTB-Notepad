//! Fuzz target: tool output stored as evidence, and hostnames taken from it.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        htb_notepad_lib::fuzz_api::evidence(text);
    }
});
