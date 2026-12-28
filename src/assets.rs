use egui::{Context, FontData, FontDefinitions, FontFamily, Id};

/// Call once before drawing. To merge with host fonts, use [`register_fonts`].
pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    register_fonts(&mut defs);
    ctx.set_fonts(defs);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Typeface {
    #[default]
    Geist,
    Manrope,
    Onest,
    Mono,
}
impl Typeface {
    pub fn family(self) -> FontFamily {
        match self {
            Self::Geist => FontFamily::Proportional,
            Self::Mono => FontFamily::Name("bitrix.mono".into()),
            Self::Manrope => FontFamily::Name("bitrix.manrope".into()),
            Self::Onest => FontFamily::Name("bitrix.onest".into()),
        }
    }
}

/// Each pack covers every variant of [`crate::Icon`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum IconSet {
    #[default]
    Bitrix,
    Tabler,
    Phosphor,
}

impl IconSet {
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::unique("bitrix.icons"), self));
        ctx.request_repaint();
    }

    pub fn current(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Id::unique("bitrix.icons")))
            .unwrap_or_default()
    }

    pub(crate) fn family(self) -> Option<FontFamily> {
        match self {
            Self::Bitrix => None,
            Self::Tabler => Some(FontFamily::Name("bitrix.tabler".into())),
            Self::Phosphor => Some(FontFamily::Name("bitrix.phosphor".into())),
        }
    }
}

/// Adds bundled families while preserving application fallbacks. Safe to repeat.
pub fn register_fonts(defs: &mut FontDefinitions) {
    if let shadcn_egui_core::FontSource::Variable { data, .. } =
        &shadcn_egui_font_geist::FONT.source
    {
        defs.font_data
            .insert("geist".into(), FontData::from_static(data).into());
        let chain = defs.families.entry(FontFamily::Proportional).or_default();
        chain.retain(|n| n != "geist");
        chain.insert(0, "geist".into());
    }
    for (family, name, bytes) in [
        (
            Typeface::Mono.family(),
            "bitrix.mono",
            include_bytes!("../assets/JetBrainsMono.ttf").as_slice(),
        ),
        (
            Typeface::Manrope.family(),
            "bitrix.manrope",
            include_bytes!("../assets/Manrope.ttf").as_slice(),
        ),
        (
            Typeface::Onest.family(),
            "bitrix.onest",
            include_bytes!("../assets/Onest.ttf").as_slice(),
        ),
    ] {
        defs.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        let mut chain = defs
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        chain.insert(0, name.into());
        defs.families.insert(family, chain);
    }
    for (set, name, bytes) in [
        (
            IconSet::Tabler,
            "bitrix.tabler",
            include_bytes!("../assets/Tabler.ttf").as_slice(),
        ),
        (
            IconSet::Phosphor,
            "bitrix.phosphor",
            include_bytes!("../assets/Phosphor.ttf").as_slice(),
        ),
    ] {
        defs.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        defs.families
            .insert(set.family().unwrap(), vec![name.into()]);
    }
}
