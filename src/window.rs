//! Opt-in client decorations. Movement, resizing and snapping belong to the window manager.
use crate::{FrameStyle, Icon, Theme, focus, hit, icon_button, mark, text};
use egui::{
    Align, Align2, CursorIcon, Layout, PointerButton, Rect, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, ViewportBuilder, ViewportCommand, pos2, vec2, viewport::ResizeDirection,
};

#[must_use]
pub struct WindowFrame<'a> {
    title: &'a str,
    style: FrameStyle,
    labels: [&'a str; 4],
    resizable: bool,
}
impl<'a> WindowFrame<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            style: FrameStyle::default(),
            labels: ["Свернуть", "Развернуть", "Восстановить", "Закрыть"],
            resizable: true,
        }
    }

    pub fn style(mut self, style: FrameStyle) -> Self {
        self.style = style;
        self
    }
    /// Minimize, maximize, restore and close, in this order.
    pub fn labels(mut self, labels: [&'a str; 4]) -> Self {
        self.labels = labels;
        self
    }

    /// Pass `false` for a window of a fixed size, like Bitrix Shift itself. It has no maximize
    /// button and no resize edges. Turn off resizing in the viewport builder as well.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Apply to the root viewport at creation. Use a transparent renderer clear color.
    pub fn viewport(builder: ViewportBuilder) -> ViewportBuilder {
        builder
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_maximize_button(true)
            .with_minimize_button(true)
    }

    /// egui asks Windows for a shadow, but Windows draws it square, so it shows behind the rounded
    /// corners. Call once at startup with `eframe::CreationContext::winit_window`.
    #[cfg(windows)]
    pub fn remove_shadow(window: &winit::window::Window) {
        use winit::platform::windows::WindowExtWindows;
        window.set_undecorated_shadow(false);
    }

    /// Call once at the root of the native viewport, before adding any other UI.
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        self.draw(ui, true, |_, ui| body(ui))
    }

    /// The first `Ui` of the body is the free part of the header, between the mark and the window
    /// buttons. Put [`Tabs`](crate::Tabs) of the `Plain` variant there. It has no title, and its
    /// empty places still move the window.
    pub fn show_with_header<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui, &mut Ui) -> R) -> R {
        self.draw(ui, false, body)
    }

    fn draw<R>(self, ui: &mut Ui, has_title: bool, body: impl FnOnce(&mut Ui, &mut Ui) -> R) -> R {
        let t = Theme::current(ui.ctx());
        let bounds = ui.max_rect();
        let (maximized, fullscreen) = ui.input(|i| {
            let viewport = i.viewport();
            let [maximized, fullscreen] = [viewport.maximized, viewport.fullscreen];
            (maximized.unwrap_or(false), fullscreen.unwrap_or(false))
        });
        let fills_screen = maximized || fullscreen;
        let s = self.style;
        let radius = if fills_screen { 0 } else { s.radius };
        ui.painter().rect_filled(bounds, radius, t.background);
        if !fills_screen {
            ui.painter().rect_stroke(
                bounds,
                radius,
                Stroke::new(s.border, t.raised),
                StrokeKind::Inside,
            );
        }
        let mut header = bounds;
        header.set_height(s.header.min(bounds.height()));
        let free = self.header(ui, header, &t, maximized, has_title);
        let row = Layout::left_to_right(Align::Center);
        let slot = UiBuilder::new().id_salt("bitrix-header").max_rect(free);
        let mut slot = ui.new_child(slot.layout(row));
        let mut area = bounds.shrink(s.padding);
        area.set_top(header.bottom());
        let mut content = ui.new_child(UiBuilder::new().id_salt("bitrix-content").max_rect(area));
        content.set_clip_rect(area.expand(s.edge).intersect(ui.clip_rect()));
        let result = body(&mut slot, &mut content);
        if self.resizable && !fills_screen {
            self.resize_handles(ui, bounds);
        }
        result
    }

    /// Returns the part of the header that is free of the mark and the buttons.
    fn header(&self, ui: &Ui, area: Rect, t: &Theme, maximized: bool, has_title: bool) -> Rect {
        let s = self.style;
        let center = area.left_center();
        let logo = Rect::from_center_size(
            center + vec2(s.padding + s.mark / 2., 0.),
            egui::Vec2::splat(s.mark),
        );
        mark(ui.painter(), logo);
        let button = |index: f32| {
            Rect::from_center_size(
                area.right_center() - vec2(s.right + (index + 0.5) * s.button, 0.),
                egui::Vec2::splat(s.button),
            )
        };
        let minimize = button(if self.resizable { 2. } else { 1. });
        let at = logo.right_center() + vec2(s.title_gap, 0.);
        if has_title {
            text(self.title)
                .size(s.title_size)
                .weight(s.weight)
                .color(t.text)
                .width((minimize.left() - at.x - s.edge).max(0.))
                .at(ui.painter(), at, Align2::LEFT_CENTER);
        }
        let mut title = area;
        title.set_right(minimize.left());
        // Bare senses, here and on the edges: invisible areas must not become Tab stops.
        // The header of a fullscreen window has nowhere to move.
        let sense = if ui.input(|i| i.viewport().fullscreen == Some(true)) {
            Sense::hover()
        } else {
            Sense::CLICK | Sense::DRAG
        };
        let drag = ui.interact(title, ui.make_persistent_id("bitrix-title"), sense);
        if self.resizable && drag.double_clicked_by(PointerButton::Primary) {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if drag.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        if icon_button(
            ui,
            minimize,
            Icon::Minimize,
            self.labels[0],
            t.background,
            t.muted,
        ) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if self.resizable {
            self.maximize(ui, button(1.), t, maximized);
        }
        if icon_button(
            ui,
            button(0.),
            Icon::Close,
            self.labels[3],
            t.background,
            t.muted,
        ) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
        title.with_min_x(at.x.min(title.right()))
    }

    fn maximize(&self, ui: &Ui, r: Rect, t: &Theme, maximized: bool) {
        let label = self.labels[if maximized { 2 } else { 1 }];
        let response = hit(ui, "bitrix-maximize", r, label, true);
        let s = self.style;
        let hover = crate::Effects::current(ui.ctx()).hover.toggle(
            ui.ctx(),
            response.id.with("hover"),
            response.hovered(),
            t.motion.hover,
        );
        let fill = t.background.lerp_to_gamma(t.raised, hover);
        let stroke = Stroke::new(s.glyph_stroke, t.muted.lerp_to_gamma(t.text, hover));
        let p = ui.painter();
        p.rect_filled(r, s.button_radius, fill);
        let mut square = Rect::from_center_size(r.center(), egui::Vec2::splat(s.glyph));
        if maximized {
            let offset = vec2(s.offset, -s.offset) / 2.;
            square = square.shrink(s.offset / 2.);
            p.rect_stroke(
                square.translate(offset),
                s.glyph_radius,
                stroke,
                StrokeKind::Middle,
            );
            square = square.translate(-offset);
            p.rect_filled(square, s.glyph_radius, fill);
        }
        p.rect_stroke(square, s.glyph_radius, stroke, StrokeKind::Middle);
        focus(ui, &response, s.button_radius);
        if response.on_hover_text(label).clicked() {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
    }

    fn resize_handles(&self, ui: &Ui, r: Rect) {
        use ResizeDirection::*;
        let s = self.style;
        let (x, y, right, bottom) = (r.left(), r.top(), r.right(), r.bottom());
        let corner = s.corner.min(r.width() / 2.).min(r.height() / 2.);
        let edge = s.edge.min(corner);
        let zone = |a, b, c, d| Rect::from_min_max(pos2(a, b), pos2(c, d));
        let handles = [
            (
                North,
                CursorIcon::ResizeVertical,
                zone(x + corner, y, right - corner, y + edge),
            ),
            (
                South,
                CursorIcon::ResizeVertical,
                zone(x + corner, bottom - edge, right - corner, bottom),
            ),
            (
                West,
                CursorIcon::ResizeHorizontal,
                zone(x, y + corner, x + edge, bottom - corner),
            ),
            (
                East,
                CursorIcon::ResizeHorizontal,
                zone(right - edge, y + corner, right, bottom - corner),
            ),
            (
                NorthWest,
                CursorIcon::ResizeNwSe,
                zone(x, y, x + corner, y + corner),
            ),
            (
                SouthEast,
                CursorIcon::ResizeNwSe,
                zone(right - corner, bottom - corner, right, bottom),
            ),
            (
                NorthEast,
                CursorIcon::ResizeNeSw,
                zone(right - corner, y, right, y + corner),
            ),
            (
                SouthWest,
                CursorIcon::ResizeNeSw,
                zone(x, bottom - corner, x + corner, bottom),
            ),
        ];
        for (dir, cursor, area) in handles {
            let id = ui.make_persistent_id(("bitrix-edge", dir as u8));
            let handle = ui.interact(area, id, Sense::DRAG).on_hover_cursor(cursor);
            if handle.drag_started_by(PointerButton::Primary) {
                ui.ctx()
                    .send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }
}
