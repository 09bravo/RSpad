use std::{fs::File, io::Write};

use rfd::AsyncFileDialog;
use slint::SharedString;

slint::include_modules!();
fn main() {
    let slint = MainWindow::new().unwrap();
    let weak = slint.as_weak();
    slint.on_save_file(move || {
        let weak = weak.clone();
        smol::spawn(async move {
            let path = AsyncFileDialog::new() // TODO: stoped from paincking on cancelling
                .set_directory("/")
                .save_file()
                .await
                .expect("Failed to launch native file manager");
            let path = path.path();
            let path = SharedString::from(path.to_string_lossy().to_string());
            weak.upgrade_in_event_loop(move |slint| {
                let mut file = File::create(path).unwrap();
                let text = slint.get_text();
                file.write_all(text.as_bytes()).unwrap(); // TODO: better error handling
            })
            .unwrap();
        })
        .detach();
    });
    slint.run().unwrap();
}
