fn main() {
    // Declaring the app's commands makes Tauri generate one permission per
    // command, so each must be granted explicitly in capabilities/ (least privilege).
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "pick_vault",
            "open_last_vault",
            "list_tree",
            "read_note",
            "write_note",
            "create_note",
            "create_folder",
            "delete_entry",
            "create_box",
            "get_box",
            "update_box",
            "delete_box",
            "append_timeline",
            "preview_scan",
            "import_scan",
            "get_guide",
            "set_step_state",
            "set_step_command",
            "seed_playbooks",
            "open_reference",
            "pick_inbox",
            "list_inbox",
            "preview_inbox",
            "import_inbox",
            "search",
            "backlinks",
            "resolve_link",
            "get_loot",
            "save_loot",
            "vault_summary",
            "box_usage",
            "export_preview",
            "export_save",
            "close_window",
        ]),
    ))
    .expect("failed to run tauri-build");
}
