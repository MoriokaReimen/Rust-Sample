use eframe::egui;
use tracing::{info, error};

pub struct Gui {
    core: core::Core,

    // Silly app state.
    value: u32,
    count: u32,
}

impl Default for Gui {
    fn default() -> Self {
        info!("Instanciate Gui");
        let core = core::Core::new().expect("Error");
        let value = 1;
        let count = 0;

        Self { core, value, count }
    }
}

impl eframe::App for Gui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update the counter with the async response.
        if let Ok(incr) = self.core.try_get() {
            info!("Process Done");
            self.count += incr;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Press the button to initiate an HTTP request.");
            ui.label("If successful, the count will increase by the following value.");
            ui.add(egui::Slider::new(&mut self.value, 1..=120).text("value"));

            if ui.button(format!("Count: {}", self.count)).clicked() {
                info!("Count Invoked");
                self.core.send_req(self.value);
            }
        });
        ctx.request_repaint();
    }
}
