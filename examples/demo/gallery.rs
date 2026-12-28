use bitrix_ui::*;
use egui::{Align2, Ui, vec2};
use std::time::Duration;

pub const NEW: &[&str] = &[
    "Waveform",
    "Spectrum",
    "LevelMeter",
    "ActivityGrid",
    "Sparkline",
    "RingProgress",
    "AnimatedCounter",
    "Knob",
    "RangeSlider",
    "HoldButton",
    "ReorderList",
    "LoadingCard",
    "Stepper",
    "ToastStack",
];
const WEEK: usize = 7;
const WEEKS: usize = 26;
const SAMPLES: usize = 128;
const BANDS: usize = 36;
const STEPS: [&str; 3] = ["Выбор", "Передача", "Готово"];
const HOLD: Duration = Duration::from_secs(1);

pub struct Gallery {
    progress: f32,
    volume: f32,
    range: [f32; 2],
    items: [&'static str; 3],
    count: u64,
    step: usize,
    toasts: ToastStack,
    wave: [f32; SAMPLES],
    levels: [f32; BANDS],
    activity: [usize; WEEK * WEEKS],
}

impl Default for Gallery {
    fn default() -> Self {
        let mut toasts = ToastStack::new();
        toasts.push("Файлы добавлены", Duration::from_secs(4));
        toasts.push("Ссылка скопирована", Duration::from_secs(6));
        let mut gallery = Self {
            progress: 0.62,
            volume: 0.74,
            range: [0.18, 0.78],
            items: ["Запись.wav", "Обложка.png", "Заметки.txt"],
            count: 12849,
            step: 1,
            toasts,
            wave: std::array::from_fn(|i| {
                let x = i as f32;
                (x * 0.42).sin().abs() * 0.22 + ((x * 0.13).sin() * (x * 0.76).cos()).abs() * 0.78
            }),
            levels: [0.; BANDS],
            activity: std::array::from_fn(|i| (i * i / 13 + i * 31 + i / 5) % 7usize),
        };
        gallery.refresh();
        gallery
    }
}
impl Gallery {
    fn refresh(&mut self) {
        self.levels = std::array::from_fn(|i| {
            let x = i as f32 + self.count as f32;
            self.volume * (0.1 + 0.68 * (x * 0.18).sin().abs() + 0.22 * (x * 3.49).cos().abs())
        });
        self.activity.rotate_left(WEEK);
        for value in &mut self.activity {
            if *value > 4 {
                *value = 0;
            }
        }
    }
    pub fn component(&mut self, ui: &mut Ui, name: &str) {
        match name {
            "Waveform" => {
                ui.add(Waveform::new(name, &self.wave, &mut self.progress));
            }
            "Spectrum" => {
                ui.add(Spectrum::new(name, &self.levels));
            }
            "LevelMeter" => {
                ui.add(LevelMeter::new(name, self.volume));
            }
            "ActivityGrid" => {
                ui.add(ActivityGrid::new(name, &self.activity, WEEK, WEEKS));
            }
            "Sparkline" => {
                ui.add(Sparkline::new(name, &self.levels));
            }
            "RingProgress" => {
                ui.add(RingProgress::new(name, self.progress));
            }
            "AnimatedCounter" => {
                ui.add(AnimatedCounter::new(name, self.count));
            }
            "Knob" => {
                if ui
                    .add(Knob::new(name, &mut self.volume, 0.0..=1.))
                    .changed()
                {
                    self.refresh();
                }
            }
            "RangeSlider" => {
                ui.add(RangeSlider::new(name, &mut self.range, 0.0..=1.));
            }
            "HoldButton" => {
                if ui
                    .add(HoldButton::new(name, "Удерживайте 1 секунду", HOLD))
                    .changed()
                {
                    self.step = (self.step + 1) % STEPS.len();
                    self.toasts.push(STEPS[self.step], Duration::from_secs(3));
                    ui.ctx().request_repaint();
                }
            }
            "ReorderList" => {
                ui.add(ReorderList::new(name, &mut self.items));
            }
            "LoadingCard" => {
                ui.add(LoadingCard::new());
            }
            "Stepper" => {
                ui.add(Stepper::new(name, &STEPS, self.step));
            }
            "ToastStack" => self.toasts.show(ui),
            _ => unreachable!(),
        }
    }

    pub fn signal(&mut self, ui: &mut Ui) {
        caption(
            ui,
            "Фрагмент",
            &format!(
                "{:.0}% — {:.0}%",
                self.range[0] * 100.,
                self.range[1] * 100.
            ),
        );
        self.component(ui, "Waveform");
        self.component(ui, "RangeSlider");
        caption(
            ui,
            "Спектр",
            &format!("Громкость  {:.0}%", self.volume * 100.),
        );
        self.component(ui, "Spectrum");
        self.component(ui, "LevelMeter");
        ui.horizontal(|ui| {
            self.component(ui, "Knob");
            self.component(ui, "RingProgress");
            ui.vertical(|ui| {
                self.component(ui, "AnimatedCounter");
                self.component(ui, "Sparkline");
            });
        });
        if ui
            .add(Field::new("update").button("Обновить данные", Kind::Main))
            .clicked()
        {
            self.count += 37;
            self.progress = (self.progress + 0.11).fract();
            self.refresh();
            ui.ctx().request_repaint();
        }
    }
    pub fn process(&mut self, ui: &mut Ui) {
        self.component(ui, "Stepper");
        caption(ui, "Очередь", "Перетащите строку");
        self.component(ui, "ReorderList");
        self.component(ui, "HoldButton");
        self.component(ui, "LoadingCard");
        if ui
            .add(Field::new("notify").button("Добавить уведомление", Kind::Alt))
            .clicked()
        {
            self.toasts
                .push("Очередь обновлена", Duration::from_secs(4));
        }
        self.component(ui, "ToastStack");
    }
    pub fn grid(&mut self, ui: &mut Ui) {
        caption(ui, "Активность", "26 недель");
        self.component(ui, "ActivityGrid");
    }
}

pub fn caption(ui: &mut Ui, label: &str, value: &str) {
    let t = Tokens::current(ui);
    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.font_size + t.gap),
        egui::Sense::hover(),
    );
    text(label).size(t.font_size).weight(600.).at(
        ui.painter(),
        area.left_center(),
        Align2::LEFT_CENTER,
    );
    text(value).size(t.font_size).color(t.muted).at(
        ui.painter(),
        area.right_center(),
        Align2::RIGHT_CENTER,
    );
}
