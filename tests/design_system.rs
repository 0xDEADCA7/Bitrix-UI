//! DESIGN_SYSTEM.md promises exact values, so its tables are compared with the code.
use bitrix_ui::*;
use egui::Color32;
use std::fmt::Debug;

const DOC: &str = include_str!("../DESIGN_SYSTEM.md");

/// Cells of the table row that starts with the given name.
fn row(name: &str) -> Vec<String> {
    let start = format!("| `{name}` |");
    let mut rows = DOC.lines().filter(|line| line.starts_with(&start));
    let row = rows
        .next()
        .unwrap_or_else(|| panic!("{name} is not documented"));
    assert!(rows.next().is_none(), "{name} is documented twice");
    row.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().trim_matches('`').to_owned())
        .collect()
}

fn show(value: &dyn Debug) -> String {
    format!("{value:?}").trim_end_matches(".0").to_owned()
}

/// Every field with its default. A new field does not compile until it is listed here.
macro_rules! defaults {
    ($type:ident { $($field:ident),* $(,)? }) => {{
        let $type { $($field),* } = $type::default();
        vec![$((concat!(stringify!($type), "::", stringify!($field)), show(&$field))),*]
    }};
}

#[test]
fn style_tables_match_defaults() {
    let styles = [
        defaults!(Metrics {
            chart,
            dial,
            stroke,
            track,
            thumb,
            bar,
            bar_gap,
            cell,
            cell_gap,
            cell_radius,
            counter_size,
            weight,
            peak_hold,
            shimmer,
            shimmer_width,
            card_height,
            poster_ratio,
            poster_radius,
            banner,
            banner_radius,
            frame,
            card_radius,
            card_padding,
            row,
            tall_row,
            drop_zone,
        }),
        defaults!(Motion {
            hover,
            toggle,
            progress,
            pulse
        }),
        defaults!(Effects {
            hover,
            toggle,
            progress,
            focus_width,
            focus_color,
            hover_mix,
            press_mix,
            pulse_depth,
        }),
        defaults!(FrameStyle {
            radius,
            border,
            padding,
            header,
            mark,
            title_gap,
            title_size,
            weight,
            button,
            button_radius,
            right,
            glyph,
            glyph_stroke,
            glyph_radius,
            offset,
            edge,
            corner,
        }),
        defaults!(WidgetStyle {
            tokens,
            metrics,
            width,
            height,
            duration,
            easing
        }),
        defaults!(ButtonStyle {
            fill,
            ink,
            radius,
            size,
            weight,
            family
        }),
        defaults!(ControlStyle {
            accent,
            fill,
            ink,
            radius,
            size,
            gap,
            duration,
            easing
        }),
        defaults!(SwitchStyle {
            padding,
            hit_padding,
            radius,
            knob_radius,
            active,
            inactive,
            duration,
            easing,
        }),
        defaults!(DropdownStyle {
            radius,
            popup_radius,
            item_radius,
            row_height,
            max_rows,
            size,
            gap,
            fill,
            popup_fill,
        }),
        defaults!(PinStyle {
            count,
            gap,
            radius,
            size,
            mask
        }),
        defaults!(KeypadStyle {
            row_height,
            gap,
            radius,
            digit_size,
            digit_weight,
            icon_size
        }),
    ];
    for (name, value) in styles.into_iter().flatten() {
        let cells = row(name);
        assert_eq!(cells[1], value, "{name}");
        // The default itself must be inside the documented range.
        let range = cells[2].rsplit("или ").next().unwrap();
        let bounds = range
            .split_once('–')
            .and_then(|(low, high)| Some((low.parse::<f32>().ok()?, high.parse::<f32>().ok()?)));
        if let (Some((low, high)), Ok(value)) = (bounds, value.parse::<f32>()) {
            assert!(
                (low..=high).contains(&value),
                "{name}: {value} not in {range}"
            );
        }
    }
}

#[test]
fn colors_and_layout_match_the_theme() {
    let theme = Theme::default();
    let colors = [
        ("BG", BG, theme.background),
        ("SURFACE", SURFACE, theme.surface),
        ("RAISED", RAISED, theme.raised),
        ("TEXT", TEXT, theme.text),
        ("MUTED", MUTED, theme.muted),
        ("BAD", BAD, theme.error),
    ];
    for (name, color, themed) in colors {
        let [r, g, b, _] = color.to_array();
        assert_eq!(row(name)[1], format!("#{r:02X}{g:02X}{b:02X}"));
        assert_eq!(color, themed);
    }
    for (name, value) in [("W", W), ("H", H), ("X", X), ("FULL", FULL), ("GAP", GAP)] {
        assert_eq!(row(name)[1], show(&value), "{name}");
    }
    let Tokens {
        accent,
        ink,
        muted,
        surface,
        border,
        background,
        height,
        gap,
        radius,
        font_size,
    } = Tokens::from_theme(&theme);
    let named = |color: Color32| colors.iter().find(|c| c.1 == color).unwrap().0.to_owned();
    for (name, value) in [
        ("Tokens::accent", named(accent)),
        ("Tokens::ink", named(ink)),
        ("Tokens::muted", named(muted)),
        ("Tokens::surface", named(surface)),
        ("Tokens::border", named(border)),
        ("Tokens::background", named(background)),
        ("Tokens::height", show(&height)),
        ("Tokens::gap", show(&gap)),
        ("Tokens::radius", show(&radius)),
        ("Tokens::font_size", show(&font_size)),
    ] {
        assert_eq!(row(name)[1], value, "{name}");
    }
}

#[test]
fn every_component_has_a_section() {
    let headings: String = DOC.lines().filter(|l| l.starts_with('#')).collect();
    for name in [
        "button",
        "icon_button",
        "switch",
        "choice",
        "Tabs",
        "dropdown",
        "Control",
        "Field",
        "Chip",
        "Favorite",
        "Search",
        "row",
        "Avatar",
        "AvatarGroup",
        "Identity",
        "EmptyState",
        "Table",
        "SortHeader",
        "Pagination",
        "VirtualList",
        "Skeleton",
        "PinPad",
        "PinInput",
        "NumericKeypad",
        "Qr",
        "progress",
        "waiting",
        "done",
        "failed",
        "scroll_style",
        "Waveform",
        "Spectrum",
        "LevelMeter",
        "ActivityGrid",
        "Sparkline",
        "RateChart",
        "RingProgress",
        "AnimatedCounter",
        "Knob",
        "RangeSlider",
        "HoldButton",
        "ReorderList",
        "LoadingCard",
        "Stepper",
        "ToastStack",
        "Poster",
        "Banner",
        "Filmstrip",
        "ListItem",
        "Menu",
        "Card",
        "Setting",
        "DropZone",
        "TileProgress",
    ] {
        assert!(headings.contains(name), "{name}");
    }
    assert!(DOC.contains("WindowFrame"));
}
