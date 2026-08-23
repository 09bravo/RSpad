use std::{fs::File, io::Write};

use slint::SharedString;

slint::include_modules!();
fn main() {
    let slint = MainWindow::new().unwrap();
    let weak = slint.as_weak();
    slint.on_save_file(move || {
        let weak = weak.clone();
        smol::spawn(async move {
            let file = rfd::AsyncFileDialog::new().pick_file().await;
            if let Some(file) = file {
            let file = file.path();
            let file = SharedString::from(file.to_string_lossy().to_string());
            weak.upgrade_in_event_loop(move |slint| {
             let mut file = File::create(file).unwrap();
             let text = slint.get_text();
             file.write_all(text.as_bytes()).unwrap(); // TODO: better error handling
            }).unwrap(); 
            }
        })
        .detach();
    });
    slint.run().unwrap();
}
