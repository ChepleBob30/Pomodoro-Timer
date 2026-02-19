use egui::{IconData, Vec2, ViewportBuilder};
use pages::RcApp;
use std::{fs::File, io::Read, sync::Arc};
mod pages;

fn main() {
    let (mut raw_data, mut w, mut h) = (None, None, None);
    if let Ok(mut file) = File::open("assets/images/light_icon.png") {
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).unwrap();
        let img_bytes = buffer;
        let img = image::load_from_memory(&img_bytes).unwrap();
        let color_data = img.into_rgba8();
        (w, h) = (Some(color_data.width()), Some(color_data.height()));
        raw_data = Some(color_data.into_raw());
    };
    eframe::run_native(
        "Pomodoro Timer",
        eframe::NativeOptions {
            centered: true,
            vsync: false,
            viewport: ViewportBuilder {
                app_id: Some("Pomodoro Timer".to_string()),
                resizable: Some(false),
                title: Some("Pomodoro Timer".to_string()),
                icon: if let (Some(raw_data), Some(w), Some(h)) = (raw_data, w, h) {
                    Some(Arc::new(IconData {
                        rgba: raw_data,
                        width: w,
                        height: h,
                    }))
                } else {
                    None
                },
                min_inner_size: Some(Vec2 {
                    x: 700_f32,
                    y: 350_f32,
                }),
                inner_size: Some(Vec2 {
                    x: 700_f32,
                    y: 350_f32,
                }),
                ..Default::default()
            },
            ..Default::default()
        },
        Box::new(|_cc| {
            let app = rust_constructor::App::default()
                .current_page("Launch")
                .tick_interval(0.01);
            let app = RcApp::new(app);
            Ok(Box::new(app))
        }),
    )
    .unwrap();
}
