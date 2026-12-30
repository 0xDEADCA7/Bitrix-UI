mod capture;
mod gallery;
mod legacy;
use bitrix_ui::*;
use egui::{Ui, ViewportBuilder, vec2};

#[derive(Default)]
struct Demo {
    tab: usize,
    selection: usize,
    sample: legacy::Legacy,
    gallery: gallery::Gallery,
}

impl Demo {
    fn catalog(&mut self, ui: &mut Ui) {
        self.gallery.grid(ui);
        ui.add_space(X);
        gallery::caption(ui, "Компоненты", "Bitrix UI");
        let (r, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), Tokens::current(ui).height),
            egui::Sense::hover(),
        );
        if dropdown(
            ui,
            "catalog",
            r,
            "Компонент",
            legacy::NAMES,
            &mut self.selection,
        ) {
            self.sample = legacy::Legacy::default();
        }
        let name = legacy::NAMES[self.selection];
        let (area, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), legacy::height(name)),
            egui::Sense::hover(),
        );
        self.sample.draw(ui, name, area);
    }

    fn content(&mut self, ui: &mut Ui) {
        let t = Tokens::current(ui);
        ui.spacing_mut().item_spacing = vec2(t.gap, t.gap);
        let tabs = [
            Tab::new(0, "Сигнал"),
            Tab::new(1, "Процесс"),
            Tab::new(2, "Каталог"),
            Tab::new(3, "Полка"),
            Tab::new(4, "Форма"),
        ];
        ui.add(Tabs::new("page", &tabs, &mut self.tab));
        ui.add_space(t.gap);
        egui::ScrollArea::vertical()
            .id_salt(self.tab)
            .auto_shrink([false, false])
            .show(ui, |ui| match self.tab {
                0 => self.gallery.signal(ui),
                1 => self.gallery.process(ui),
                3 => self.gallery.shelf(ui),
                4 => self.gallery.form(ui),
                _ => self.catalog(ui),
            });
    }

    fn window(&mut self, ui: &mut Ui) {
        WindowFrame::new("Bitrix UI").show(ui, |ui| {
            self.content(ui);
        });
    }
}
impl eframe::App for Demo {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.window(ui);
    }
}
fn main() -> eframe::Result {
    let capture = std::env::args().any(|arg| arg == "--capture");
    let viewport = ViewportBuilder::default()
        .with_inner_size([W, H])
        .with_icon(app_icon(64));
    let viewport = if capture {
        viewport.with_resizable(false)
    } else {
        WindowFrame::viewport(viewport.with_min_inner_size([W, FULL]))
    };
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Bitrix UI",
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx);
            #[cfg(windows)]
            if let Some(window) = cc.winit_window() {
                WindowFrame::remove_shadow(window);
            }
            if capture {
                Theme {
                    motion: Motion::OFF,
                    ..Default::default()
                }
                .install(&cc.egui_ctx);
                Ok(Box::<capture::Capture>::default())
            } else {
                Ok(Box::<Demo>::default())
            }
        }),
    )
}
