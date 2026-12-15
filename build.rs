fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.rc");
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Resource ID 1 is what GPUI's Windows backend loads as the window
        // class icon (`LoadImageW(module, 1, IMAGE_ICON, ...)`), so Explorer,
        // the taskbar and Alt+Tab all pick up the Mise Deck icon from the exe.
        embed_resource::compile("assets/app-icon.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
