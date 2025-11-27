slint::include_modules!();

use std::path::Path;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), slint::PlatformError> {
    let ui = ImageUploader::new()?;

    let ui_handle = ui.as_weak();

    ui.run()
}
