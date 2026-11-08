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
            "create_box",
            "get_box",
            "update_box",
            "append_timeline",
            "close_window",
        ]),
    ))
    .expect("failed to run tauri-build");
}
