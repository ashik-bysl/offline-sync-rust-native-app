slint::include_modules!();

mod application;
mod domain;
mod infrastructure;
mod presentation;
mod shared;

fn main() -> Result<(), slint::PlatformError> {
    infrastructure::logging::info("Starting Slint Rust desktop application");

    application::app::App::new()?.run()
}
