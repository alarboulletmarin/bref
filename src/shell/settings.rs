//! Settings: theme, fonts, text size and the other choices of the palette.

use crate::platform::config;
use crate::{logic::prefs::write_hex, ui::theme::ACCENTS};
use super::*;

impl Shell {
    /// Applies the appearance settings to the whole window.
    pub(super) fn restyle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = Theme::of(&self.prefs, window.appearance());
        self.theme = theme;
        window.set_background_appearance(backdrop(&self.prefs));
        for pane in &self.panes {
            pane.editor.update(cx, |e, cx| e.set_theme(theme, cx));
        }
        if let Some(palette) = &self.palette {
            palette.update(cx, |p, cx| p.set_theme(theme, cx));
        }
        if let Some(find) = &self.settings.find {
            find.update(cx, |f, cx| f.set_theme(theme, cx));
        }
        if let Some(accent) = &self.settings.accent {
            accent.update(cx, |f, cx| f.set_theme(theme, cx));
        }
        cx.notify();
    }

    /// Choice list for a setting: the choice
    /// browsed applies as a preview, Enter keeps it, Escape returns to the previous one.
    pub(super) fn choose_setting(&mut self, setting: Setting, window: &mut Window, cx: &mut Context<Self>) {
        if self.vault.is_none() {
            return;
        }
        // The theme's default is not one of the list: it follows the system, light or dark.
        let default = match setting {
            Setting::Theme => tr("Default: Bref, light or dark like the system", "Par défaut : Bref, clair ou sombre comme le système"),
            Setting::Accent => tr("The theme's own", "Celle du thème"),
            _ => tr("Default", "Par défaut"),
        };
        // The accents: the presets by name, and the one typed in the settings, as it is written, when it is none of them.
        let accents: Vec<(String, String)> = {
            let presets = ACCENTS.iter().map(|(rgb, name)| (name().to_string(), write_hex(*rgb)));
            let typed = Some(self.prefs.accent.clone()).filter(|a| !a.is_empty() && !ACCENTS.iter().any(|p| write_hex(p.0) == *a));
            presets.chain(typed.map(|a| (a.clone(), a))).collect()
        };
        // Page width and big tables: a short fixed list, without "Default"; the
        // choice is stored under its key, its labels follow the language.
        let fixed: Option<Vec<(&'static str, &'static str)>> = match setting {
            Setting::Page => Some(Page::ALL.map(|p| (p.key(), p.label())).into()),
            Setting::Wide => Some(Wide::ALL.map(|w| (w.key(), w.label())).into()),
            Setting::Bar => Some(vec![("on", tr("Shown", "Affichée")), ("off", tr("Hidden", "Masquée"))]),
            Setting::Motion => Some(vec![("on", tr("On", "Activées")), ("off", tr("Off", "Désactivées"))]),
            _ => None,
        };
        let (mut options, current): (Vec<String>, &str) = match (setting, &fixed) {
            (Setting::Page, Some(list)) => (list.iter().map(|o| o.1.to_string()).collect(), Page::of(&self.prefs.page).label()),
            (Setting::Wide, Some(list)) => (list.iter().map(|o| o.1.to_string()).collect(), Wide::of(&self.prefs.wide).label()),
            (Setting::Bar, Some(list)) => (list.iter().map(|o| o.1.to_string()).collect(), if self.prefs.bar == "off" { list[1].1 } else { list[0].1 }),
            (Setting::Motion, Some(list)) => (list.iter().map(|o| o.1.to_string()).collect(), if self.prefs.motion == "off" { list[1].1 } else { list[0].1 }),
            (Setting::Theme, _) => (THEMES.iter().map(|t| t.0.to_string()).collect(), &self.prefs.theme),
            (Setting::Accent, _) => (
                accents.iter().map(|a| a.0.clone()).collect(),
                accents.iter().find(|a| a.1 == self.prefs.accent).map_or("", |a| a.0.as_str()),
            ),
            _ => (
                FAMILIES.get().into_iter().flatten().map(|f| f.to_string()).collect(),
                if setting == Setting::Font { &self.prefs.font } else { &self.prefs.mono },
            ),
        };
        let current = if fixed.is_some() {
            current
        } else {
            // The current choice moves to the top, just under "Default".
            if let Some(i) = options.iter().position(|o| o == current) {
                let chosen = options.remove(i);
                options.insert(0, chosen);
            }
            options.insert(0, default.to_string());
            if current.is_empty() { default } else { current }
        };
        let (theme, before) = (self.theme, self.prefs.clone());
        let palette = cx.new(|cx| Palette::choose(setting.label(), options, current, theme, cx));
        cx.subscribe_in(&palette, window, move |this, _, event, window, cx| {
            match event {
                PaletteEvent::Preview(name) | PaletteEvent::Submit(name) => {
                    let value = if name == default { String::new() } else { name.clone() };
                    // The chosen label becomes the key that is saved again.
                    let key = fixed.iter().flatten().find(|o| o.1 == name).map_or_else(String::new, |o| o.0.to_string());
                    match setting {
                        Setting::Theme => this.prefs.theme = value,
                        Setting::Font => this.prefs.font = value,
                        Setting::Mono => this.prefs.mono = value,
                        Setting::Page => this.prefs.page = key,
                        Setting::Wide => this.prefs.wide = key,
                        Setting::Bar => this.prefs.bar = key,
                        Setting::Motion => this.prefs.motion = key,
                        Setting::Accent => this.prefs.accent = accents.iter().find(|a| a.0 == value).map_or_else(String::new, |a| a.1.clone()),
                    }
                }
                _ => this.prefs = before.clone(),
            }
            if !matches!(event, PaletteEvent::Preview(_)) {
                this.palette = None;
                window.focus(&this.pane().editor.focus_handle(cx));
                this.keep(config::File::Settings, &this.prefs.to_text(), cx);
            }
            this.restyle(window, cx);
            // The accent's field on the settings page follows the preview, the choice and Escape alike.
            if setting == Setting::Accent {
                this.show_accent(window, cx);
            }
        })
        .detach();
        window.focus(&palette.focus_handle(cx));
        self.palette = Some(palette);
        cx.notify();
    }

    /// Enlarges or shrinks the note text; `None` returns to the original size.
    pub(super) fn resize_text(&mut self, by: Option<f32>, window: &mut Window, cx: &mut Context<Self>) {
        let size = by.map_or(Prefs::SIZE, |by| self.prefs.size + by);
        self.prefs = Prefs::parse(&Prefs { size, ..self.prefs.clone() }.to_text());
        self.keep(config::File::Settings, &self.prefs.to_text(), cx);
        self.restyle(window, cx);
    }
}

/// What the system draws behind the window: its blur when asked for, otherwise plain transparency, which the
/// app's own frame needs anyway (its rounded corners and shadow); an opaque ground covers it.
pub(super) fn backdrop(prefs: &Prefs) -> WindowBackgroundAppearance {
    if prefs.blurred() { WindowBackgroundAppearance::Blurred } else { WindowBackgroundAppearance::Transparent }
}
