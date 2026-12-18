#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() {
    if let Err(e) = project04::app::launch(false) {
        project04::app::log_error(&e);
        std::process::exit(1)
    }
}
