use egui::{Color32, Context, FontFamily, Id, style::ScrollAnimation};

/// Optional overrides. Unspecified fields inherit the application theme.
#[derive(Clone, Default)]
pub struct ButtonStyle {
    pub fill: Option<Color32>,
    pub ink: Option<Color32>,
    pub radius: Option<u8>,
    pub size: Option<f32>,
    pub weight: Option<f32>,
    pub family: Option<FontFamily>,
}

#[derive(Clone)]
pub struct Theme {
    pub motion: Motion,
    pub background: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub error: Color32,
    pub family: FontFamily,
    pub primary: ButtonStyle,
    pub secondary: ButtonStyle,
    pub disabled: ButtonStyle,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            motion: Motion::default(),
            background: crate::BG,
            surface: crate::SURFACE,
            raised: crate::RAISED,
            text: crate::TEXT,
            muted: crate::MUTED,
            error: crate::BAD,
            family: FontFamily::Proportional,
            primary: Default::default(),
            secondary: Default::default(),
            disabled: Default::default(),
        }
    }
}

impl Theme {
    pub fn install(self, ctx: &Context) {
        HostAnimations::follow(ctx, self.motion);
        ctx.data_mut(|d| d.insert_temp(Id::unique("bitrix_ui.theme"), self));
        ctx.request_repaint();
    }
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Id::unique("bitrix_ui.theme")))
            .unwrap_or_default()
    }
}
/// Transition times are in seconds. Pulse speed is in radians per second.
#[derive(Clone, Copy)]
pub struct Motion {
    pub hover: f32,
    pub toggle: f32,
    pub progress: f32,
    pub pulse: f64,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            hover: 0.12,
            toggle: 0.14,
            progress: 0.25,
            pulse: 2.4,
        }
    }
}
impl Motion {
    pub const OFF: Self = Self {
        hover: 0.0,
        toggle: 0.0,
        progress: 0.0,
        pulse: 0.0,
    };
}

/// Fading of popups and scrolling belong to egui and have no other switch than its style.
/// The values chosen by the host wait here while motion is off.
#[derive(Clone, Copy)]
struct HostAnimations {
    time: f32,
    scroll: ScrollAnimation,
}
impl HostAnimations {
    fn follow(ctx: &Context, motion: Motion) {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            Self::follow_style(ctx, theme, motion);
        }
    }

    fn follow_style(ctx: &Context, theme: egui::Theme, motion: Motion) {
        let id = Id::unique(("bitrix_ui.host_animations", theme));
        let saved = ctx.data(|d| d.get_temp::<Self>(id));
        let next = match saved {
            None if motion.toggle <= 0.0 => {
                let style = ctx.style_of(theme);
                let host = Self {
                    time: style.animation_time,
                    scroll: style.scroll_animation,
                };
                ctx.data_mut(|d| d.insert_temp(id, host));
                Self {
                    time: 0.0,
                    scroll: ScrollAnimation::none(),
                }
            }
            Some(host) if motion.toggle > 0.0 => {
                ctx.data_mut(|d| d.remove::<Self>(id));
                host
            }
            _ => return,
        };
        ctx.style_mut_of(theme, |style| {
            style.animation_time = next.time;
            style.scroll_animation = next.scroll;
        });
    }
}

/// Interpolate a normalized value with a stable id and a caller-defined easing curve.
pub fn transition(
    ctx: &Context,
    id: Id,
    active: bool,
    seconds: f32,
    ease: impl FnOnce(f32) -> f32,
) -> f32 {
    let target = if active { 1.0 } else { 0.0 };
    let t = ctx.animate_value_with_time(id, target, seconds.max(0.0));
    ease(t)
}

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: f64,
    end: f64,
}

// Keep the previous value for reversals, but let egui reclaim old catalog rows.
// Sweeping in batches avoids walking every tween on every frame. All windows share
// the cache, so a window that has not been drawn since the last sweep keeps its tweens.
#[derive(Default)]
struct Tweens {
    entries: egui::IdMap<Entry>,
    drawn: egui::ViewportIdSet,
    passes: u8,
}

struct Entry {
    tween: Tween,
    window: egui::ViewportId,
    used: bool,
}

impl egui::cache::CacheTrait for Tweens {
    fn update(&mut self) {
        const SWEEP_INTERVAL: u8 = 32;
        self.passes += 1;
        if self.passes == SWEEP_INTERVAL {
            self.entries.retain(|_, entry| {
                std::mem::take(&mut entry.used) || !self.drawn.contains(&entry.window)
            });
            self.drawn.clear();
            self.passes = 0;
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Curves preserve endpoints and keep opacity and geometry in bounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Easing {
    #[default]
    Linear,
    Smooth,
    EaseOut,
    EaseIn,
}

impl Easing {
    pub fn sample(self, t: f32) -> f32 {
        let t = fraction(t);
        match self {
            Self::Linear => t,
            Self::Smooth => t * t * (3.0 - 2.0 * t),
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseIn => t * t * t,
        }
    }

    /// Interpolate between arbitrary values. Reversals start at the visible value.
    pub fn animate(self, ctx: &Context, id: Id, target: f32, seconds: f32) -> f32 {
        let now = ctx.input(|i| i.time);
        let window = ctx.viewport_id();
        let target = if target.is_finite() { target } else { 0.0 };
        let settled = Tween {
            from: target,
            to: target,
            start: now,
            end: now,
        };
        let (value, active) = ctx.memory_mut(|m| {
            let cache = m.caches.cache::<Tweens>();
            cache.drawn.insert(window);
            let entry = cache.entries.entry(id).or_insert(Entry {
                tween: settled,
                window,
                used: true,
            });
            entry.used = true;
            let state = &mut entry.tween;
            if !seconds.is_finite() || seconds <= 0.0 {
                *state = settled;
                return (target, false);
            }
            let value = if now >= state.end || state.end <= state.start {
                state.to
            } else {
                let t = ((now - state.start) / (state.end - state.start)) as f32;
                egui::lerp(state.from..=state.to, self.sample(t))
            };
            if target != state.to {
                // A stream of progress samples must not restart the slow beginning of
                // an ease-in on every frame. Preserve the deadline while moving forward.
                let continuing = now < state.end && (state.to - value) * (target - value) > 0.0;
                let end = if continuing {
                    state.end.min(now + seconds as f64)
                } else {
                    now + seconds as f64
                };
                *state = Tween {
                    from: value,
                    to: target,
                    start: now,
                    end,
                };
            }
            (value, value != target)
        });
        if active {
            ctx.request_repaint();
        }
        value
    }

    pub(crate) fn toggle(self, ctx: &Context, id: Id, active: bool, seconds: f32) -> f32 {
        // Preserve the original first frame and reversal speed for the default curve.
        if self == Self::Linear {
            return ctx.animate_bool_with_time(id, active, seconds.max(0.0));
        }
        self.animate(ctx, id, if active { 1.0 } else { 0.0 }, seconds)
    }

    pub(crate) fn value(self, ctx: &Context, id: Id, target: f32, seconds: f32) -> f32 {
        if self == Self::Linear {
            return ctx.animate_value_with_time(id, target, seconds.max(0.0));
        }
        self.animate(ctx, id, target, seconds)
    }
}

pub(crate) fn fraction(x: f32) -> f32 {
    if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }
}

/// Companion settings kept separate so existing Theme and Motion literals still compile.
#[derive(Clone, Copy, Debug)]
pub struct Effects {
    pub hover: Easing,
    pub toggle: Easing,
    pub progress: Easing,
    pub focus_width: f32,
    pub focus_color: Option<Color32>,
    pub hover_mix: f32,
    pub press_mix: f32,
    pub pulse_depth: f32,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            hover: Easing::Linear,
            toggle: Easing::Linear,
            progress: Easing::Linear,
            focus_width: 1.5,
            focus_color: None,
            hover_mix: 0.07,
            press_mix: 0.14,
            pulse_depth: 1.0,
        }
    }
}
impl Effects {
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Id::unique("bitrix.effects")))
            .unwrap_or_default()
    }
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::unique("bitrix.effects"), self));
        ctx.request_repaint();
    }
}

impl Motion {
    /// Larger factors make all animations faster. Nonpositive speeds stop them.
    pub fn speed(self, factor: f32) -> Self {
        if !factor.is_finite() || factor <= 0.0 {
            return Self::OFF;
        }
        Self {
            hover: self.hover / factor,
            toggle: self.toggle / factor,
            progress: self.progress / factor,
            pulse: self.pulse * factor as f64,
        }
    }
}

/// Disabling a transition in the theme also disables local overrides.
pub(crate) fn duration(global: f32, local: Option<f32>) -> f32 {
    if global <= 0.0 {
        0.0
    } else {
        local.unwrap_or(global)
    }
}

/// Companion metrics for charts, feedback and input. Kept out of public Theme literals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub chart: f32,
    pub dial: f32,
    pub stroke: f32,
    pub track: f32,
    pub thumb: f32,
    pub bar: f32,
    pub bar_gap: f32,
    pub cell: f32,
    pub cell_gap: f32,
    pub cell_radius: u8,
    pub counter_size: f32,
    pub weight: f32,
    pub peak_hold: f32,
    pub shimmer: f32,
    pub shimmer_width: f32,
    pub card_height: f32,
    /// Width of a cover divided by its height.
    pub poster_ratio: f32,
    pub poster_radius: u8,
    pub banner: f32,
    pub banner_radius: u8,
    /// Height of a picture in a `Filmstrip`.
    pub frame: f32,
    pub card_radius: u8,
    pub card_padding: f32,
    /// Height of a `Setting` without a note.
    pub row: f32,
    /// Height of a `Setting` with a note.
    pub tall_row: f32,
    pub drop_zone: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            chart: 76.,
            dial: 88.,
            stroke: 2.,
            track: 6.,
            thumb: 10.,
            bar: 3.,
            bar_gap: 3.,
            cell: 12.,
            cell_gap: 3.,
            cell_radius: 3,
            counter_size: 32.,
            weight: 600.,
            peak_hold: 0.65,
            shimmer: 1.6,
            shimmer_width: 0.32,
            card_height: 56.,
            poster_ratio: 0.75,
            poster_radius: 20,
            banner: 240.,
            banner_radius: 28,
            frame: 64.,
            card_radius: 28,
            card_padding: crate::X,
            row: 56.,
            tall_row: 72.,
            drop_zone: 108.,
        }
    }
}
impl Metrics {
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::unique("bitrix.metrics"), self));
        ctx.request_repaint();
    }
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Id::unique("bitrix.metrics")))
            .unwrap_or_default()
    }
}
/// Width of a tabular digit relative to the counter font size.
pub(crate) const DIGIT_ADVANCE: f32 = 0.68;
/// Relative line lengths of the loading portrait.
pub(crate) const TITLE_FILL: f32 = 0.56;
pub(crate) const DETAIL_FILL: f32 = 0.82;

/// Geometry of the optional Shift-style native frame, in egui points.
#[derive(Clone, Copy, Debug)]
pub struct FrameStyle {
    pub radius: u8,
    pub border: f32,
    pub padding: f32,
    pub header: f32,
    pub mark: f32,
    pub title_gap: f32,
    pub title_size: f32,
    pub weight: f32,
    pub button: f32,
    pub button_radius: u8,
    pub right: f32,
    pub glyph: f32,
    pub glyph_stroke: f32,
    pub glyph_radius: u8,
    pub offset: f32,
    pub edge: f32,
    pub corner: f32,
}
impl Default for FrameStyle {
    fn default() -> Self {
        Self {
            radius: 28,
            border: 1.,
            padding: crate::X,
            header: 56.,
            mark: 22.,
            title_gap: 20.,
            title_size: 15.,
            weight: 500.,
            button: 36.,
            button_radius: 12,
            right: 16.,
            glyph: 11.,
            glyph_stroke: 1.5,
            glyph_radius: 2,
            offset: 3.,
            edge: 6.,
            corner: 16.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tween_cache_evicts_disappearing_rows_but_remembers_visible_ones() {
        let ctx = Context::default();
        let active = Id::unique("active");
        let entries = || ctx.memory_mut(|m| m.caches.cache::<Tweens>().entries.len());
        for n in 0..500 {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                Easing::Smooth.animate(ui.ctx(), active, 0., 0.25);
                Easing::Smooth.animate(ui.ctx(), Id::unique(n), 1., 0.25);
            });
            out.textures_delta.clear();
        }
        assert!(entries() < 500);
        assert_eq!(Easing::Smooth.animate(&ctx, active, 1., 0.25), 0.);
        for _ in 0..100 {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                Easing::Smooth.animate(ui.ctx(), active, 1., 0.25);
            });
            out.textures_delta.clear();
        }
        assert_eq!(entries(), 1);
    }

    #[test]
    fn quiet_window_keeps_its_tweens_while_another_one_is_drawn() {
        let ctx = Context::default();
        let animate = |window, name, target| {
            let mut value = f32::NAN;
            let mut input = egui::RawInput {
                viewport_id: window,
                ..Default::default()
            };
            input.viewports.insert(window, Default::default());
            let mut out = ctx.run_ui(input, |ui| {
                value = Easing::Smooth.animate(ui.ctx(), Id::unique(name), target, 0.25);
            });
            out.textures_delta.clear();
            value
        };
        let quiet = egui::ViewportId::from_hash_of("quiet");
        animate(quiet, "switch", 0.);
        for _ in 0..200 {
            animate(egui::ViewportId::ROOT, "spinner", 1.);
        }
        assert_eq!(animate(quiet, "switch", 1.), 0.);
    }
}
