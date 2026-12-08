fn main() {
    const UI_FILES: &[&str] = &[
        "ui/app-window.slint",
        "ui/components/button.slint",
        "ui/components/header.slint",
        "ui/components/sidebar.slint",
        "ui/components/dialog.slint",
        "ui/components/sign_in.slint",
        "ui/pages/dashboard.slint",
        "ui/pages/settings.slint",
        "ui/pages/profile.slint",
        "ui/pages/auth.slint",
        "ui/styles/colors.slint",
        "ui/styles/typography.slint",
    ];

    for file in UI_FILES {
        println!("cargo:rerun-if-changed={file}");
    }

    slint_build::compile("ui/app-window.slint").expect("Failed to compile the Slint UI");
}
