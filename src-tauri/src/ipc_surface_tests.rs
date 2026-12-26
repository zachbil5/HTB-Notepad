//! Tests on the IPC surface and the webview's security settings (docs/security.md#webview-hardening):
//! the five command lists agree, the capability grants nothing beyond the
//! app's own commands, and tauri.conf.json keeps isolation and a strict CSP.

// The IPC surface is declared in five places (AGENTS.md#adding-or-renaming-an-ipc-command). A command that is
// missing from any of them fails only at runtime, so check they all agree.
use std::collections::BTreeSet;

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).unwrap_or_else(|| panic!("{start:?} not found")) + start.len();
    let to = text[from..].find(end).unwrap_or_else(|| panic!("{end:?} not found")) + from;
    &text[from..to]
}

/// Every '…' or "…" string in `text`.
fn quoted(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == '\'' || c == '"' {
            if let Some(len) = text[i + 1..].find(c) {
                out.insert(text[i + 1..i + 1 + len].to_string());
                chars.nth(len);
            }
        }
    }
    out
}

#[test]
fn command_lists_agree() {
    let handler: BTreeSet<String> = between(include_str!("lib.rs"), "generate_handler![", "]")
        .split(',')
        .filter_map(|c| c.trim().strip_prefix("commands::"))
        .filter_map(|path| path.rsplit("::").next().map(str::to_string))
        .collect();
    let build = quoted(between(include_str!("../build.rs"), ".commands(&[", "]"));
    let caps: BTreeSet<String> = quoted(between(include_str!("../capabilities/main.json"), "\"permissions\"", "]"))
        .into_iter()
        .filter(|p| p != ": [")
        .filter_map(|p| p.strip_prefix("allow-").map(|c| c.replace('-', "_")))
        .collect();
    let isolation = quoted(between(include_str!("../../isolation/index.js"), "new Set([", "])"));
    let api_src = include_str!("../../src/lib/api/commands.ts");
    let api: BTreeSet<String> = api_src
        .match_indices("invoke")
        .filter_map(|(i, _)| {
            let rest = &api_src[i + "invoke".len()..];
            let rest = if rest.starts_with('<') { &rest[rest.find(">('")? + 1..] } else { rest };
            let name = rest.strip_prefix("('")?;
            Some(name[..name.find('\'')?].to_string())
        })
        .collect();

    assert!(handler.len() > 20, "parsed {} handler commands", handler.len());
    assert_eq!(build, handler, "build.rs AppManifest vs lib.rs generate_handler!");
    assert_eq!(caps, handler, "capabilities/main.json vs lib.rs");
    assert_eq!(isolation, handler, "isolation/index.js ALLOWED vs lib.rs");
    assert_eq!(api, handler, "src/lib/api/commands.ts invoke calls vs lib.rs");
}

fn tauri_conf() -> serde_json::Value {
    serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json is JSON")
}

/// The webview may only call the app's own commands: no core, fs, shell,
/// dialog or opener permissions (those plugins are used from Rust only).
#[test]
fn capability_grants_only_app_commands() {
    let cap: serde_json::Value = serde_json::from_str(include_str!("../capabilities/main.json")).expect("capability is JSON");
    assert_eq!(cap["windows"], serde_json::json!(["main"]));
    let permissions = cap["permissions"].as_array().expect("permissions list");
    assert!(!permissions.is_empty());
    for perm in permissions {
        let name = perm.as_str().unwrap_or_else(|| panic!("permission must be a plain name, not scoped: {perm}"));
        assert!(name.starts_with("allow-") && !name.contains(':'), "unexpected permission {name:?}");
    }
    assert!(cap.get("remote").is_none(), "no remote URLs may use the capability");
}

/// Isolation stays on, the Tauri global isn't injected, and the CSP blocks
/// inline/eval scripts, remote origins, objects and form posts.
#[test]
fn webview_security_settings_hold() {
    let conf = tauri_conf();
    let app = &conf["app"];
    assert_eq!(app["withGlobalTauri"], false);
    assert_eq!(app["security"]["pattern"]["use"], "isolation");
    for which in ["csp", "devCsp"] {
        let csp = &app["security"][which];
        let get = |k: &str| csp[k].as_str().unwrap_or_else(|| panic!("{which}.{k} missing")).to_string();
        assert_eq!(get("default-src"), "'self'", "{which}");
        assert_eq!(get("script-src"), "'self'", "{which}: no inline or eval scripts");
        assert_eq!(get("object-src"), "'none'", "{which}");
        assert_eq!(get("base-uri"), "'none'", "{which}");
        assert_eq!(get("form-action"), "'none'", "{which}");
        for (directive, value) in csp.as_object().expect("csp is a map") {
            let v = value.as_str().unwrap_or_default();
            assert!(!v.contains("unsafe-eval"), "{which}.{directive} allows eval");
            assert!(
                !v.contains("https:") && !v.contains("http://*") && !v.split_whitespace().any(|t| t == "*"),
                "{which}.{directive} allows remote origins: {v}"
            );
        }
    }
}

/// The isolation hook rejects anything that isn't one of the app's commands.
#[test]
fn isolation_hook_rejects_unknown_commands() {
    let js = include_str!("../../isolation/index.js");
    assert!(js.contains("window.__TAURI_ISOLATION_HOOK__"), "hook installed");
    assert!(js.contains("!ALLOWED.has(payload.cmd)") && js.contains("throw new Error"), "unknown commands are refused");
}
