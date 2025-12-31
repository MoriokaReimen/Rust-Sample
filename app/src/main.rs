mod gui;
use tracing::info;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    info!("Start Initialization");

    // Run the GUI in the main thread.
    let _ = eframe::run_native(
        "Hello egui + tokio",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(gui::Gui::default()))),
    );

    info!("Finalize App");
    Ok(())
}
