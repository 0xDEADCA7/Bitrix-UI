use super::{gallery, legacy};
use bitrix_ui::*;
use egui::{Context, RawInput, Ui, ViewportCommand};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
pub struct Capture {
    demo: super::Demo,
    gallery: gallery::Gallery,
    index: Arc<AtomicUsize>,
    sent: Option<usize>,
    sample: legacy::Legacy,
}

fn save(img: &egui::ColorImage, name: &str, height: f32) {
    let group = if legacy::NAMES.contains(&name) {
        "after"
    } else {
        "new"
    };
    let dir = std::path::Path::new("docs/screenshots").join(group);
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
    let h = (height + 2. * X).ceil() as usize;
    assert_eq!(img.width(), W as usize);
    let mut encoder = png::Encoder::new(file, img.width() as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(
            &img.pixels()[..img.width() * h]
                .iter()
                .flat_map(|p| p.to_array())
                .collect::<Vec<_>>(),
        )
        .unwrap();
}
impl eframe::App for Capture {
    fn raw_input_hook(&mut self, _: &Context, input: &mut RawInput) {
        input.events.clear();
        input.time = Some(1.);
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.pixels_per_point() != 1. {
            ctx.set_pixels_per_point(1.);
            return;
        }
        let i = self.index.load(Ordering::Acquire);
        let pages = ["Signal", "Process", "Catalog", "Shelf", "Form"];
        let Some(&name) = legacy::NAMES
            .iter()
            .chain(gallery::NEW)
            .chain(&pages)
            .nth(i)
        else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        };

        ui.painter().rect_filled(ui.max_rect(), 0, BG);
        let h = if let Some(page) = pages.iter().position(|&n| n == name) {
            self.demo.tab = page;
            self.demo.window(ui);
            H - 2. * X
        } else if i < legacy::NAMES.len() {
            let h = legacy::height(name);
            self.sample.draw(ui, name, rect(X, X, FULL, h));
            h
        } else {
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt(name).max_rect(rect(
                X,
                X,
                FULL,
                H - 2. * X,
            )));
            let gap = Tokens::current(&child).gap;
            child.spacing_mut().item_spacing = egui::Vec2::splat(gap);
            self.gallery.open_menu = name == "Menu";
            // The clock stands still, so an open menu would stay half faded in.
            let fade = if self.gallery.open_menu {
                0.
            } else {
                egui::Style::default().animation_time
            };
            ctx.all_styles_mut(|style| style.animation_time = fade);
            self.gallery.component(&mut child, name);
            child.min_rect().height()
        };
        if self.sent != Some(i) && !ctx.will_discard() {
            self.sent = Some(i);
            let index = self.index.clone();
            let next = ctx.clone();
            ctx.request_screenshot(move |img| {
                save(&img, name, h);
                index.fetch_add(1, Ordering::Release);
                next.request_repaint();
            });
        }
    }
}
