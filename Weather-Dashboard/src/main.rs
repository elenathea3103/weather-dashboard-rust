use eframe::egui;

mod api;
mod app;
mod models;
mod storage;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Weather Dashboard",
        options,
        Box::new(|creation_context| {
            creation_context
                .egui_ctx
                .set_visuals(egui::Visuals::light());

            let app = app::WeatherApp::default();
            Box::new(app)
        }),
    )
}
