//! Pages of the flow widgets: sound, data, input, catalog and blocks of a screen.
use bitrix_ui::*;
use eframe::egui::{
    ColorImage, Context, Rect, TextureHandle, Ui, UiBuilder, load::SizedTexture, pos2, vec2,
};
use std::time::Duration;

const SAMPLES: usize = 140;
const BANDS: usize = 36;
const WEEK: usize = 7;
const WEEKS: usize = 26;
const PICTURE: [usize; 2] = [320, 240];
const MIDDLE: f32 = 252.0;
const ALBUMS: [&str; 3] = ["Pacific", "Northern line", "Quiet rooms"];
const LANGUAGES: [&str; 3] = ["English", "Deutsch", "Polski"];
const STEPS: [&str; 3] = ["Files", "Code", "Transfer"];
const ACTIONS: [&str; 3] = ["Open", "Show in folder", "Remove"];
const NOTICE: Duration = Duration::from_secs(4);

/// What the page around the canvas controls.
pub struct Props<'a> {
    pub page: &'a str,
    pub label: &'a str,
    pub width: f32,
    /// From 0 to 100. A widget may change it.
    pub value: &'a mut f32,
}

pub struct Showcase {
    wave: [f32; SAMPLES],
    levels: [f32; BANDS],
    days: [usize; WEEK * WEEKS],
    range: [f32; 2],
    items: [&'static str; 3],
    frame: usize,
    album: usize,
    language: usize,
    subtitles: bool,
    toasts: ToastStack,
    picture: Option<TextureHandle>,
    page: String,
    /// The height of the page in the last frame, to keep it in the middle.
    height: f32,
}

impl Default for Showcase {
    fn default() -> Self {
        Self {
            wave: std::array::from_fn(|i| {
                let x = i as f32;
                (x * 0.42).sin().abs() * 0.22 + ((x * 0.13).sin() * (x * 0.76).cos()).abs() * 0.78
            }),
            levels: std::array::from_fn(|i| {
                let x = i as f32;
                0.1 + 0.68 * (x * 0.18).sin().abs() + 0.22 * (x * 3.49).cos().abs()
            }),
            days: std::array::from_fn(|i| {
                let level = (i * i / 13 + i * 31 + i / 5) % 7;
                if level > 4 { 0 } else { level }
            }),
            range: [0.18, 0.78],
            items: ["Recording.wav", "Cover.png", "Notes.txt"],
            frame: 1,
            album: 0,
            language: 0,
            subtitles: true,
            toasts: ToastStack::new(),
            picture: None,
            page: String::new(),
            height: 0.0,
        }
    }
}

impl Showcase {
    /// Draws the page in the middle of the canvas. Returns an event to show under it.
    pub fn show(&mut self, ui: &mut Ui, props: Props<'_>) -> Option<&'static str> {
        if self.page != props.page {
            self.page = props.page.to_owned();
            self.height = 0.0;
        }
        let top = MIDDLE - self.height / 2.0;
        let area = Rect::from_min_size(
            pos2((W - props.width) / 2.0, top),
            vec2(props.width, H - top),
        );
        let mut child = ui.new_child(UiBuilder::new().id_salt(props.page).max_rect(area));
        child.spacing_mut().item_spacing = vec2(GAP, GAP);
        let event = self.draw(&mut child, props);
        let height = child.min_rect().height();
        if height != self.height {
            self.height = height;
            ui.ctx().request_repaint();
        }
        event
    }

    fn draw(&mut self, ui: &mut Ui, props: Props<'_>) -> Option<&'static str> {
        let Props {
            page, label, value, ..
        } = props;
        let mut part = *value / 100.0;
        let mut event = None;
        match page {
            "waveform" => {
                ui.add(Waveform::new(page, &self.wave, &mut part).label(label));
            }
            "spectrum" => {
                let levels = self.levels.map(|level| level * part);
                ui.add(Spectrum::new(page, &levels).label(label));
            }
            "level-meter" => {
                ui.add(LevelMeter::new(page, part));
            }
            "activity-grid" => {
                ui.add(ActivityGrid::new(page, &self.days, WEEK, WEEKS).label(label));
            }
            "sparkline" => {
                ui.add(Sparkline::new(page, &self.levels).label(label));
            }
            "rate-chart" => {
                let disk = self.levels.map(|level| level * 0.6);
                ui.add(RateChart::new(page, &self.levels).line(&disk).label(label));
            }
            "ring-progress" => {
                ui.add(RingProgress::new(page, part));
            }
            "tile-progress" => {
                ui.add(TileProgress::new("known", Some(part)).label(label));
                ui.add(TileProgress::new("unknown", None).label("Preparing"));
            }
            "counter" => {
                ui.add(AnimatedCounter::new(page, *value as u64));
            }
            "knob" => {
                ui.add(Knob::new(page, &mut part, 0.0..=1.0).label(label));
            }
            "range-slider" => {
                let slider = RangeSlider::new(page, &mut self.range, 0.0..=1.0);
                ui.add(slider.labels("Start", "End"));
            }
            "hold-button" => {
                let button = HoldButton::new(page, label, Duration::from_secs(1));
                event = ui.add(button).changed().then_some("Confirmed");
            }
            "reorder-list" => {
                let list = ReorderList::new(page, &mut self.items);
                event = ui.add(list).changed().then_some("Moved");
            }
            "poster" => {
                let picture = self.picture(ui.ctx());
                let poster = Poster::new(page, label, Some(picture)).badge("New");
                event = ui
                    .add(poster.part(Some(part)))
                    .clicked()
                    .then_some("Opened");
            }
            "banner" => {
                let picture = self.picture(ui.ctx());
                ui.add(Banner::new(page, label, Some(picture)).caption("Album, 2026"));
            }
            "filmstrip" => {
                let pictures = [Some(self.picture(ui.ctx())); 6];
                ui.add(Filmstrip::new(page, &pictures, &mut self.frame).label(label));
            }
            "list-item" => {
                let picture = self.picture(ui.ctx());
                for (index, album) in ALBUMS.into_iter().enumerate() {
                    let item = ListItem::new(album, album).picture(Some(picture));
                    if ui.add(item.selected(index == self.album)).clicked() {
                        self.album = index;
                    }
                }
            }
            "menu" => {
                let button = ui.add(Field::new(page).button(label, Kind::Alt));
                let chosen = Menu::new(&ACTIONS).on_click().show(ui, &button);
                event = chosen.map(|index| ACTIONS[index]);
            }
            "card" => Card::new().rows().show(ui, |ui| {
                let place = Setting::new("Language").control(148.0).show(ui);
                let language = &mut self.language;
                dropdown(ui, "language", place, "Language", &LANGUAGES, language);
                let row = Setting::new(label).note("The file appears next to the video");
                let edge = row.control(44.0).show(ui).right_center();
                switch(ui, edge, &mut self.subtitles, label);
            }),
            "drop-zone" => {
                let zone = DropZone::new(page, label).note("or click to choose");
                event = ui.add(zone).clicked().then_some("Clicked");
            }
            "stepper" => {
                let step = (part * STEPS.len() as f32) as usize;
                ui.add(Stepper::new(page, &STEPS, step));
            }
            "toasts" => {
                if ui.add(Field::new(page).button("Show", Kind::Alt)).clicked() {
                    self.toasts.push(label, NOTICE);
                }
                self.toasts.show(ui);
            }
            "loading-card" => {
                ui.add(LoadingCard::new());
            }
            _ => {}
        }
        *value = part * 100.0;
        event
    }

    /// A drawn landscape instead of a cover.
    fn picture(&mut self, ctx: &Context) -> SizedTexture {
        let texture = self.picture.get_or_insert_with(|| {
            let [width, height] = PICTURE;
            let pixels = (0..width * height).map(|i| {
                let (x, y) = ((i % width) as f32, (i / width) as f32);
                let hill = |scale: f32, top: f32| y > top + 24.0 * (x / scale).sin();
                match (hill(31.0, 180.0), hill(57.0, 130.0)) {
                    (true, _) => RAISED,
                    (_, true) => MUTED.lerp_to_gamma(RAISED, 0.5),
                    _ => MUTED.lerp_to_gamma(TEXT, y / height as f32),
                }
            });
            let image = ColorImage::new(PICTURE, pixels.collect());
            ctx.load_texture("album", image, Default::default())
        });
        SizedTexture::from_handle(texture)
    }
}
