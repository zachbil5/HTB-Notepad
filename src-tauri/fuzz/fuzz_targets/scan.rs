//! Fuzz target: nmap output (XML, normal, grepable).
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        htb_notepad_lib::fuzz_api::scan(text);
    }
});
