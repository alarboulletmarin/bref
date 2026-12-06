//! Colours and page geometry: the themes, how one is picked from the preferences and the system
//! appearance, and the contrast rules (WCAG) that keep text readable.

use gpui::{BoxShadow, Hsla, Pixels, WindowAppearance, hsla, point, px, rgb};

use crate::{lang::tr, logic::prefs::Prefs};

/// Width of the text column ("Page width" setting).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    Narrow,
    #[default]
    Normal,
    Wide,
    /// The whole room of the window.
    Full,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Narrow, Page::Normal, Page::Wide, Page::Full];

    pub fn key(self) -> &'static str {
        match self {
            Page::Narrow => "narrow",
            Page::Normal => "normal",
            Page::Wide => "wide",
            Page::Full => "full",
        }
    }

    /// An unknown or missing setting means the normal width.
    pub fn of(key: &str) -> Self {
        Self::ALL.into_iter().find(|p| p.key() == key).unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Page::Narrow => tr("Narrow", "Étroite"),
            Page::Normal => tr("Normal", "Normale"),
            Page::Wide => tr("Wide", "Large"),
            Page::Full => tr("Full width", "Pleine largeur"),
        }
    }

    /// The widest column, for text of `size` px: it follows the body size, so that
    /// the number of characters per line stays the same when zooming in.
    pub fn measure(self, size: f32) -> Pixels {
        let base = match self {
            Page::Narrow => 560.,
            Page::Normal => 720.,
            Page::Wide => 960.,
            Page::Full => return px(f32::MAX),
        };
        px(base * size / 16.)
    }
}

/// Where a table wider than the text column goes ("Wide tables" setting).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Wide {
    /// It stays in the column and scrolls sideways.
    Column,
    /// It overflows on both sides, centered on the window.
    #[default]
    Centered,
}

impl Wide {
    pub const ALL: [Wide; 2] = [Wide::Column, Wide::Centered];

    pub fn key(self) -> &'static str {
        match self {
            Wide::Column => "column",
            Wide::Centered => "center",
        }
    }

    pub fn of(key: &str) -> Self {
        Self::ALL.into_iter().find(|w| w.key() == key).unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Wide::Column => tr("In the text column", "Dans la colonne du texte"),
            Wide::Centered => tr("Centered, wider than the text", "Centrés, plus larges que le texte"),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub struct Theme {
    pub bg: Hsla,
    pub text: Hsla,
    pub dim: Hsla,
    /// Secondary text that stays readable (4.5:1 on the background and the panel): labels, hints,
    /// counters. `dim` stays for Markdown markers, which do not need to be read.
    pub soft: Hsla,
    pub accent: Hsla,
    pub selection: Hsla,
    pub code_bg: Hsla,
    pub panel: Hsla,
    pub border: Hsla,
    /// The window's own background, a step darker than `bg` (see `ground_of`): the sheets (`bg`) lie on it.
    /// Its alpha is the window's opacity (`Prefs::ground_alpha`), 1 when opaque: the desktop shows through it.
    pub ground: Hsla,
    /// Strings and numbers of a code block.
    pub string: Hsla,
    pub number: Hsla,
    /// Lines that are not text but must be seen (3:1): graph edges, diagram strokes.
    pub line: Hsla,
    /// The surface of a hovered button or row: a little of the text over what is under it, so that it
    /// reads on `bg`, `panel`, `code_bg` and `selection` alike, and is never the colour of a line.
    pub hover: Hsla,
    /// The same, a little stronger, while the pointer is down (`.active`).
    pub pressed: Hsla,
    /// Size of the note's body text, in pixels.
    pub size: f32,
    /// Scale of the interface around the note (panel, menus, help, palette): it follows the note's size,
    /// 1 at 16, from 0.85 to 1.5 so that the panel stays usable.
    pub ui: f32,
    pub page: Page,
    pub wide: Wide,
    /// Formatting bar at the bottom of the note.
    pub bar: bool,
    /// Short fades when a panel, the format bar or a folder opens; off: everything is instant.
    pub motion: bool,
    /// Fonts of the text and of the code: the chosen ones, otherwise the app's.
    pub sans: &'static str,
    pub mono: &'static str,
}

/// Offered themes: (name, [background, text, faint, accent, code background, panel, border]).
/// The first two are Bref's, dark and light, which follow the system.
pub const THEMES: &[(&str, [u32; 7])] = &[
    ("Bref Dark", [0x1b1a19, 0xe4e0da, 0x77716a, 0xe0926b, 0x262423, 0x242221, 0x3a3735]),
    ("Bref Light", [0xfbfaf8, 0x26231f, 0xa8a29a, 0xb4532a, 0xf1eeea, 0xffffff, 0xe2ddd6]),
    ("Dracula", [0x282a36, 0xf8f8f2, 0x6272a4, 0xbd93f9, 0x21222c, 0x343746, 0x44475a]),
    ("One Dark", [0x282c34, 0xabb2bf, 0x5c6370, 0x61afef, 0x21252b, 0x2c313a, 0x3e4451]),
    ("Gruvbox Dark", [0x282828, 0xebdbb2, 0x928374, 0xfabd2f, 0x32302f, 0x3c3836, 0x504945]),
    ("Nord", [0x2e3440, 0xd8dee9, 0x616e88, 0x88c0d0, 0x3b4252, 0x3b4252, 0x4c566a]),
    ("Catppuccin Mocha", [0x1e1e2e, 0xcdd6f4, 0x6c7086, 0xcba6f7, 0x181825, 0x313244, 0x45475a]),
    ("Tokyo Night", [0x1a1b26, 0xc0caf5, 0x565f89, 0x7aa2f7, 0x16161e, 0x24283b, 0x3b4261]),
    ("Rosé Pine", [0x191724, 0xe0def4, 0x6e6a86, 0xebbcba, 0x1f1d2e, 0x26233a, 0x403d52]),
    ("Solarized Dark", [0x002b36, 0x93a1a1, 0x586e75, 0x268bd2, 0x073642, 0x073642, 0x0a4856]),
    ("Solarized Light", [0xfdf6e3, 0x586e75, 0x93a1a1, 0x268bd2, 0xeee8d5, 0xfffbf0, 0xd9d2c2]),
    ("Catppuccin Latte", [0xeff1f5, 0x4c4f69, 0x9ca0b0, 0x8839ef, 0xe6e9ef, 0xffffff, 0xccd0da]),
    ("Gruvbox Light", [0xfbf1c7, 0x3c3836, 0x928374, 0xb57614, 0xf2e5bc, 0xf9f5d7, 0xd5c4a1]),
];

/// The least lightness apart (`lightness_apart`) between a grey or near-text accent and the text: links and tags must
/// not look like text.
const ACCENT_FROM_TEXT: f32 = 1.3;

/// Links and tags in `accent` are told from body text in `text`: by lightness (`ACCENT_FROM_TEXT`), or by a clear
/// colour where the text has little colour or another hue (a pink on Nord's light grey is as light as its text, a
/// red on Catppuccin Latte's dark grey about as dark as its text, and both plainly not text). A near-black is never
/// told, even far darker than the text: in thin dark strokes a hue hardly shows (a dark red reads as black), and a
/// black link beside dark grey text reads as text. A grey has no colour at all.
fn told_from_text(accent: Hsla, text: Hsla) -> bool {
    let turn = (accent.h - text.h).abs();
    let hue_apart = turn.min(1. - turn) >= 0.08;
    let by_colour = luminance(accent) >= 0.05 && chroma(accent) >= 0.25 && (chroma(text) < 0.1 || hue_apart);
    let near_black = luminance(accent) < 0.02;
    !near_black && (lightness_apart(accent, text) >= ACCENT_FROM_TEXT || by_colour)
}

/// How far apart two colours are in lightness: a contrast ratio with more glare than WCAG's (0.1 for 0.05), which
/// counts differences among dark colours for less, as the eye does.
fn lightness_apart(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.1) / (a.min(b) + 0.1)
}

/// How colourful `c` is: its strongest channel minus its weakest, from 0 (a grey) to 1.
fn chroma(c: Hsla) -> f32 {
    let c = c.to_rgb();
    c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b)
}

/// The accent `shown` differs visibly from the one `typed`: in lightness (1.5:1), in saturation (raised or lowered
/// to tell the theme's tints apart; the lightness search keeps it), or by a colour it did not have (an off-white
/// darkened to a cream: its HSL saturation is already full). The settings row then says which colour is shown; the
/// small shift every theme makes to reach 4.5:1 is not worth a line, nor a pure colour made lighter, and so paler.
pub fn visibly_moved(typed: Hsla, shown: Hsla) -> bool {
    contrast(typed, shown) >= 1.5 || (typed.s - shown.s).abs() >= 0.15 || chroma(shown) - chroma(typed) >= 0.15
}

/// The accents offered over any theme ("Accent" setting): eight hues spread around the wheel, mid-light. A theme can
/// move them, darker on a light page and lighter on a dark one, to read at 4.5:1; the settings row says nothing
/// about that for a preset. (`0xrrggbb`, its name.)
pub const ACCENTS: [(u32, fn() -> &'static str); 8] = [
    (0xe5484d, || tr("Red", "Rouge")),
    (0xf76b15, || tr("Orange", "Orange")),
    (0xe2a336, || tr("Yellow", "Jaune")),
    (0x30a46c, || tr("Green", "Vert")),
    (0x12a594, || tr("Teal", "Sarcelle")),
    (0x0090ff, || tr("Blue", "Bleu")),
    (0x8e4ec6, || tr("Purple", "Violet")),
    (0xd6409f, || tr("Pink", "Rose")),
];

impl Theme {
    /// The chosen theme; failing that, Bref's one matching the system appearance. With an accent of the user's
    /// own, the nearest shade of it that keeps the tints of the theme apart and links told from the text
    /// (`Theme::distinct`): its nearest lightness, else the same hue more or less vivid, else black or white; when no
    /// shade does both, the nearest that keeps the tints apart.
    pub fn of(prefs: &Prefs, appearance: WindowAppearance) -> Self {
        let Some(typed) = prefs.accent_rgb().map(|c| Hsla::from(rgb(c))) else {
            return Self::with(prefs, appearance, None);
        };
        // ponytail: each candidate is a whole theme, about 8 µs in a release build. A pass tries at most 6 saturations
        // × 51 lightnesses (the steps that stay strictly between 0 and 1) plus black and white, and there are two passes:
        // 616 themes, and the typed colour as a last resort, a few milliseconds at most. A grey has a single saturation
        // (106 at most), a fully vivid colour three.
        // Most accents fit within the first steps. Paid whenever the theme is rebuilt: at startup, on a setting
        // change, when the system turns light or dark, while the palette's preview moves, and when capture opens. If
        // it ever runs per frame, cache the result by (theme, accent), or check the tints without building whole
        // themes.
        // 0, −2 %, +2 %, −4 %… of lightness: the closest that works wins. When no lightness does, the same hue more
        // vivid (a purple made pale to read on Nord comes near its grey text), then less (orange on Solarized Dark's
        // teal blends toward the same grey at any lightness).
        let near = |l: f32| (0..=100).map(move |i| l + if i % 2 == 0 { 1. } else { -1. } * ((i + 1) / 2) as f32 * 0.02);
        // Each saturation once: a vivid colour is clamped at 1 and a grey stays at 0, whatever the factor.
        let mut saturations: Vec<f32> = Vec::new();
        for by in [1., 1.25, 1.5, 2., 0.8, 0.6] {
            let s = (typed.s * by).min(1.);
            if !saturations.iter().any(|kept| (kept - s).abs() < 0.005) {
                saturations.push(s);
            }
        }
        // Black and white come last, left out of the steps (which land on them from a lightness of 0.5, a pure colour's)
        // unless typed: they have no hue left, so every shade of the typed one is tried first.
        let shades = move || {
            let saturations = saturations.clone();
            saturations
                .into_iter()
                .flat_map(move |s| near(typed.l).filter(move |l| *l == typed.l || (0.005..=0.995).contains(l)).map(move |l| Hsla { l, s, ..typed }))
                .chain([0., 1.].map(|l| Hsla { l, ..typed }))
        };
        let fits = |c: Hsla, all: bool| Some(Self::with(prefs, appearance, Some(c))).filter(|t| if all { t.distinct() } else { t.tints_apart() });
        // When no shade is both apart in its tints and told from the text (a grey on Solarized Dark, whose text is a
        // mid-grey), the tints apart come first: the underline and the tag's ground still mark links and tags. The
        // typed colour when nothing works.
        shades()
            .find_map(|c| fits(c, true))
            .or_else(|| shades().find_map(|c| fits(c, false)))
            .unwrap_or_else(|| Self::with(prefs, appearance, Some(typed)))
    }

    /// The tints drawn from the accent tell apart on the page: the open row on the sheet, the selection from the
    /// open row, the commented passage under the caret from the others. And links and tags, written in the accent,
    /// are told from the text (a near-black accent on a light theme). The themes' own accents all do; a typed one
    /// may not, since these are shares of one colour.
    fn distinct(&self) -> bool {
        self.tints_apart() && told_from_text(self.accent, self.text)
    }

    /// The tints part of `distinct`: open row, selection and commented passage tell apart on the page.
    fn tints_apart(&self) -> bool {
        let over = |c: Hsla| blend(Hsla { a: 1., ..c }, self.bg, c.a);
        let (open, picked) = (over(self.pill_tint()), over(self.selection));
        let active = over(crate::ui::widgets::passage_tint(*self, true));
        contrast(open, self.bg) >= 1.03 && contrast(picked, open) >= 1.02 && contrast(active, open) >= 1.03 && contrast(active, picked) >= 1.02
    }

    /// The theme with `custom` in place of its accent.
    fn with(prefs: &Prefs, appearance: WindowAppearance, custom: Option<Hsla>) -> Self {
        let dark = matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark);
        let system = &THEMES[if dark { 0 } else { 1 }];
        let (_, colors) = THEMES.iter().find(|t| t.0 == prefs.theme).unwrap_or(system);
        let [bg, text, dim, accent, code_bg, panel, border] = colors.map(|c| Hsla::from(rgb(c)));
        // An accent of the user's own replaces the theme's before anything is drawn from it. One close to the page
        // (a pale yellow on a light theme) is first taken to 3:1 on it, as a line that must be seen: the selection
        // and the open pill are tinted with it and would not show otherwise. The rest is the theme's own rules.
        let accent = custom.map_or(accent, |c| reach(c, bg, 3.));
        let ground = ground_of(bg);
        // What the ground looks like once translucent, over the brightest and the darkest desktop: what is written on
        // it must read on both. Opaque, they are the ground itself and nothing changes.
        let alpha = prefs.ground_alpha();
        let seen = [hsla(0., 0., 1., 1.), hsla(0., 0., 0., 1.)].map(|desk| blend(ground, desk, alpha));
        let grounds = [ground, seen[0], seen[1]];
        let (sans, mono) = crate::ui::assets::chosen_fonts(prefs);
        // The selection, as strong as the text over it allows.
        let share = (0..=15)
            .map(|i| if bg.l < 0.5 { 0.25 } else { 0.2 } - i as f32 * 0.01)
            .find(|&a| [bg, panel].iter().all(|b| contrast(text, blend(accent, *b, a)) >= 4.5))
            .unwrap_or(0.12);
        let picked = [bg, panel, blend(accent, bg, share), blend(accent, panel, share)];
        // Some themes' own text is under 4.5:1 on their code background or selected (Solarized).
        let text = picked.iter().chain([&code_bg, &ground]).fold(text, |c, b| legible(c, *b));
        // Over the desktop, a little more: room for the secondary text (`soft`) to stay a step under it.
        let text = seen.iter().fold(text, |c, b| reach(c, *b, 5.));
        // The faintest grey between text and background that still reads on the page, the panel and code.
        let soft = (0..=20)
            .map(|i| blend(text, bg, 0.5 + i as f32 * 0.025))
            .find(|c| [bg, panel, code_bg].iter().chain(&grounds).all(|b| contrast(*c, *b) >= 4.5))
            .unwrap_or(text);
        // Links and tags are written in the accent: it must read like text, selected too.
        // It also reads on the ground and in an open pill (10 % of itself over the page or the ground).
        // The pill takes its tint from the accent it holds, so it is read again from the accent made legible, until it settles.
        // Up to eight rounds, until it settles: four did for the themes' own accents, not for every typed one.
        let mut accent_read = accent;
        for _ in 0..8 {
            let pills = [bg, ground, seen[0], seen[1]].map(|under| blend(accent_read, under, 0.1));
            let next = picked.iter().chain(&grounds).chain(&pills).fold(accent_read, |c, b| legible(c, *b));
            if next == accent_read {
                break;
            }
            accent_read = next;
        }
        // Strings and numbers take the accent shifted in hue, to match each theme without a palette of their own.
        // A grey accent has no hue to shift: the code takes some colour so that strings and numbers still differ.
        let hued = Hsla { s: if accent_read.s < 0.15 { 0.5 } else { accent_read.s }, ..accent_read };
        let code = |by: f32| [bg, code_bg].iter().fold(Hsla { h: (hued.h + by).fract(), ..hued }, |c, b| legible(c, *b));
        Self {
            bg,
            text,
            dim,
            soft,
            accent: accent_read,
            string: code(0.33),
            number: code(0.6),
            line: reach(reach(dim, bg, 3.), code_bg, 3.),
            selection: accent.opacity(share),
            hover: text.opacity(0.07),
            pressed: text.opacity(0.13),
            code_bg,
            panel,
            border,
            ground: ground.opacity(alpha),
            size: prefs.size,
            ui: (prefs.size / 16.).clamp(0.85, 1.5),
            page: Page::of(&prefs.page),
            wide: Wide::of(&prefs.wide),
            bar: prefs.bar != "off",
            motion: prefs.motion != "off",
            sans,
            mono,
        }
    }
}

impl Theme {
    /// `v` pixels of the interface at its scale.
    pub fn px(&self, v: f32) -> Pixels {
        px(v * self.ui)
    }

    /// Secondary text: labels, hints, buttons of the tools (12 px at scale 1).
    pub fn font_small(&self) -> Pixels {
        self.px(12.)
    }

    /// Running interface text: rows, fields, menus (13 px at scale 1).
    pub fn font_body(&self) -> Pixels {
        self.px(13.)
    }

    /// The small radius of the interface: fields, buttons, pills, rows.
    pub fn small(&self) -> Pixels {
        self.px(6.)
    }

    /// The radius of a tab's pill.
    pub fn tab(&self) -> Pixels {
        self.px(9.)
    }

    /// The large radius: cards, bars, panels, blocks of the note.
    pub fn large(&self) -> Pixels {
        self.px(8.)
    }

    /// The radius of a sheet laid on the ground: the note, the panel, the tools.
    pub fn sheet(&self) -> Pixels {
        self.px(12.)
    }

    /// The radius of a tinted band inside a sheet (`code_bg`): kanban columns, table headers.
    pub fn band(&self) -> Pixels {
        self.px(10.)
    }

    /// The selection of a row in a list that has lost the focus: half of `selection`.
    pub fn selection_idle(&self) -> Hsla {
        self.selection.opacity(0.5)
    }

    /// The fill of the place where a dragged item would land (a drop zone, a folder under the pointer).
    pub fn drop_tint(&self) -> Hsla {
        self.accent.opacity(0.12)
    }

    /// The tint of what is open (a pill, the open row of the panel): the accent at 10 %, quieter than the selection.
    pub fn pill_tint(&self) -> Hsla {
        self.accent.opacity(0.1)
    }

    /// What sits on the page: tooltips, the dragged card, the bars over a canvas.
    pub fn lifted(&self) -> Vec<BoxShadow> {
        vec![BoxShadow { color: hsla(0., 0., 0., 0.18), offset: point(px(0.), self.px(1.)), blur_radius: self.px(6.), spread_radius: px(0.) }]
    }

    /// What covers the page: palette, menus, help, toasts.
    pub fn floating(&self) -> Vec<BoxShadow> {
        vec![BoxShadow { color: hsla(0., 0., 0., 0.28), offset: point(px(0.), self.px(6.)), blur_radius: self.px(20.), spread_radius: px(0.) }]
    }

    /// Background of a highlight (`==text==`) of color `i` (see `md::MARKS`), opaque.
    pub fn highlight(&self, i: usize) -> Hsla {
        let tint = highlight_tint(i);
        // As strong as the text over it allows.
        (0..=30).map(|k| blend(tint, self.bg, 0.4 - k as f32 * 0.01)).find(|c| contrast(self.text, *c) >= 4.5).unwrap_or(self.bg)
    }

    /// One of the five hues of the recipe (`HUES`), readable on `under`: icons of the messages, pills.
    pub fn hue(&self, h: f32, under: Hsla) -> Hsla {
        legible(Hsla { h, s: 0.7, l: 0.5, a: 1. }, under)
    }

    /// Hover of the close button: the red of the callout recipe, translucent like `hover`, so it lies on any surface.
    pub fn danger_hover(&self) -> Hsla {
        Hsla { a: 0.2, ..Hsla { h: RED, s: 0.7, l: 0.5, a: 1. } }
    }

    /// The label of a callout of hue `tint`: legible on the callout's tint (10 % over the page), then drawn
    /// a tenth of the way toward the text so that it does not outshine the body text. With no side band, the
    /// label and the tint alone say the type.
    pub fn callout_label(&self, tint: Hsla) -> Hsla {
        blend(legible(tint, blend(tint, self.bg, 0.1)), self.text, 0.1)
    }
}

/// The ground under the sheets of `bg`: its lightness lowered by 7.5 %, then by 2 % more until the two tell apart
/// (1.08:1). The hue stays and so does the saturation (up to 0.3, or a yellow sheet would get a mustard ground): a
/// warm sheet gets a warm ground, where a blend toward black would grey it.
/// Light themes get their 7.5 % at once; the dark ones, whose `bg` is already near black, need a third.
fn ground_of(bg: Hsla) -> Hsla {
    let lower = |by: f32| Hsla { l: bg.l * (1. - by), s: bg.s.min(0.3), ..bg };
    (0..25).map(|i| lower(0.075 + i as f32 * 0.02)).find(|g| contrast(*g, bg) >= 1.08).unwrap_or(hsla(0., 0., 0., 1.))
}

/// Radius of the window itself when the app draws its frame (Linux): it matches the system's corners, so it is
/// no part of the two radii of the interface.
pub fn frame_radius() -> Pixels {
    px(12.)
}

/// The shadow around the framed window, inside the transparent margin.
pub fn frame_shadow(blur: Pixels) -> Vec<BoxShadow> {
    vec![BoxShadow { color: hsla(0., 0., 0., 0.35), offset: point(px(0.), px(2.)), blur_radius: blur, spread_radius: px(0.) }]
}

/// The pure color of highlight `i`, for its badge in the formatting bar.
pub fn highlight_tint(i: usize) -> Hsla {
    Hsla { h: HIGHLIGHTS[i.min(HIGHLIGHTS.len() - 1)], s: 0.9, l: 0.55, a: 1. }
}

/// Hues of the highlights, in the order of `md::MARKS`: yellow, green, blue, pink, purple.
const HIGHLIGHTS: [f32; 5] = [0.14, 0.36, 0.58, 0.93, 0.76];

/// The five hues of the callout recipe: green, purple, orange, red, blue.
#[cfg(test)]
const HUES: [f32; 5] = [GREEN, PURPLE, ORANGE, RED, BLUE];
pub const GREEN: f32 = 0.38;
pub const RED: f32 = 0.;
const PURPLE: f32 = 0.75;
const ORANGE: f32 = 0.09;
const BLUE: f32 = 0.58;

/// The hue of a `[!TYPE]` callout (label with its brackets, any case): its tint tells its type.
pub fn callout_hue(label: &str) -> f32 {
    match label.to_ascii_lowercase().as_str() {
        "[!tip]" | "[!success]" => GREEN,
        "[!important]" => PURPLE,
        "[!warning]" => ORANGE,
        "[!caution]" | "[!danger]" | "[!error]" => RED,
        _ => BLUE,
    }
}

/// The color as three 8-bit channels, each rounded to the nearest.
pub fn rgb8(c: Hsla) -> [u8; 3] {
    let c = c.to_rgb();
    [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
}

/// The color as `#rrggbb` (opaque; see `rgb8`).
pub fn hex(c: Hsla) -> String {
    let [r, g, b] = rgb8(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Relative luminance of a color, in the WCAG sense.
fn luminance(color: Hsla) -> f32 {
    let c = color.to_rgb();
    let linear = |x: f32| if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

/// Contrast ratio of two colors (WCAG): at least 4.5 for body text.
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `color`, darkened on a light background or lightened on a dark one, just enough to
/// read on `bg`; it keeps its hue.
pub fn legible(color: Hsla, bg: Hsla) -> Hsla {
    reach(color, bg, 4.5)
}

/// `color`, moved like `legible` until its contrast with `bg` reaches `ratio`.
pub fn reach(color: Hsla, bg: Hsla, ratio: f32) -> Hsla {
    let step = if luminance(bg) > 0.18 { -0.02 } else { 0.02 };
    let mut color = color;
    while contrast(color, bg) < ratio && (0.0..=1.0).contains(&(color.l + step)) {
        color.l += step;
    }
    color
}

/// `top` laid over `under` with opacity `share`.
pub fn blend(top: Hsla, under: Hsla, share: f32) -> Hsla {
    let (a, b) = (top.to_rgb(), under.to_rgb());
    let mix = |x: f32, y: f32| x * share + y * (1. - share);
    Hsla::from(gpui::Rgba { r: mix(a.r, b.r), g: mix(a.g, b.g), b: mix(a.b, b.b), a: 1. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::WindowAppearance;

    /// Accents that push the rules to their limits: very pale, very dark, white, black, grey (no hue), pure red.
    const EXTREMES: [&str; 6] = ["#ffff99", "#111111", "#ffffff", "#000000", "#808080", "#ff0000"];

    /// Every theme with its own accent, then with each preset and each extreme accent over it: (what, prefs).
    fn looks() -> Vec<(String, Prefs)> {
        let accents = std::iter::once(String::new()).chain(ACCENTS.iter().map(|a| crate::logic::prefs::write_hex(a.0))).chain(EXTREMES.map(String::from));
        let accents: Vec<String> = accents.collect();
        THEMES
            .iter()
            .flat_map(|(name, _)| accents.iter().map(move |accent| (format!("{name} {accent}").trim().to_string(), Prefs::parse(&format!("theme={name}\naccent={accent}\n")))))
            .collect()
    }

    /// A custom accent takes the place of the theme's, and the theme's own comes back when it is cleared.
    #[test]
    fn a_custom_accent_replaces_the_themes() {
        let look = |text: &str| Theme::of(&Prefs::parse(text), WindowAppearance::Light);
        let own = look("theme=Nord\n");
        let blue = look("theme=Nord\naccent=#0090ff\n");
        assert_ne!(own.accent, blue.accent);
        assert!((blue.accent.h - Hsla::from(rgb(0x0090ff)).h).abs() < 0.01, "the hue typed is kept");
        assert!(look("theme=Nord\naccent=#gggggg\n") == own, "a broken value is the theme's accent");
        // The same accent survives a theme change, and each theme makes it read on its page.
        for name in ["Bref Light", "Bref Dark", "Gruvbox Light"] {
            let t = look(&format!("theme={name}\naccent=#0090ff\n"));
            assert!((t.accent.h - blue.accent.h).abs() < 0.01 && contrast(t.accent, t.bg) >= 4.5, "{name}");
        }
        // A near-black accent on a light theme: links and tags are still told from the text, so they are no longer
        // black (black is 1.34:1 from Bref Light's text by WCAG's measure, which is not enough to tell them in thin
        // strokes).
        for accent in ["#111111", "#000000", "#26231f"] {
            let t = look(&format!("theme=Bref Light\naccent={accent}\n"));
            assert!(lightness_apart(t.accent, t.text) >= ACCENT_FROM_TEXT, "{accent}: {:.2} from the text", lightness_apart(t.accent, t.text));
        }
        let alike: Vec<String> = looks()
            .into_iter()
            .filter(|l| !l.1.accent.is_empty())
            .map(|(name, prefs)| (name, Theme::of(&prefs, WindowAppearance::Light)))
            .filter(|(_, t)| !told_from_text(t.accent, t.text))
            // The one known exception, checked below: a grey accent on a theme whose text is itself a mid-grey.
            .filter(|(name, _)| !(name.starts_with("Solarized Dark") && ["#111111", "#ffffff", "#000000", "#808080"].iter().any(|g| name.ends_with(g))))
            .map(|(name, t)| format!("{name}: links {} look like the text {} ({:.2})", hex(t.accent), hex(t.text), lightness_apart(t.accent, t.text)))
            .collect();
        assert!(alike.is_empty(), "{}", alike.join("\n"));
        // That exception is real: no lightness of a grey keeps both the tints apart and the links told from
        // Solarized Dark's grey text, so the tints win (the underline and the tag's ground still mark links and tags).
        let solarized = Prefs::parse("theme=Solarized Dark\n");
        let grey = |i: i32| Theme::with(&solarized, WindowAppearance::Light, Some(Hsla { h: 0., s: 0., l: i as f32 / 100., a: 1. }));
        assert!((0..=100).any(|i| grey(i).tints_apart()), "some greys keep the tints apart: the text rule is what refuses them");
        for i in 0..=100 {
            let t = Theme::with(&solarized, WindowAppearance::Light, Some(Hsla { h: 0., s: 0., l: i as f32 / 100., a: 1. }));
            assert!(!(t.tints_apart() && told_from_text(t.accent, t.text)), "a grey of lightness {i} % would fit: {}", hex(t.accent));
        }
        let grey = Theme::of(&Prefs::parse("theme=Solarized Dark\naccent=#808080\n"), WindowAppearance::Light);
        assert!(grey.tints_apart(), "the tints apart come first");
        // The rule. A grey too near the text is refused; so is a dark colour, whose hue hardly shows in thin text.
        let c = |rgb: u32| Hsla::from(gpui::rgb(rgb));
        let (dark_text, nord_text) = (c(0x26231f), c(0xd8dee9));
        for (rgb, text) in [(0x111111, dark_text), (0xc8ccd4, nord_text), (0x400000, dark_text), (0x000040, dark_text), (0x2a0000, dark_text)] {
            assert!(!told_from_text(c(rgb), text), "#{rgb:06x} would pass for text");
        }
        assert!(contrast(c(0x000000), dark_text) > 1.3 && !told_from_text(c(0x000000), dark_text), "black passes for Bref Light's text");
        // A near-black passes for text even far darker than it: on Gruvbox Light's #3c3836 too.
        assert!(lightness_apart(c(0x211100), c(0x3c3836)) >= ACCENT_FROM_TEXT && !told_from_text(c(0x211100), c(0x3c3836)));
        // A clear colour is told by its hue alone, at a lightness near the text's: light on Nord, mid-dark on
        // Catppuccin Latte.
        for (rgb, text) in [(0xffb3e6, nord_text), (0xffc8a0, nord_text), (0xa5171c, c(0x4c4f69))] {
            assert!(lightness_apart(c(rgb), text) < ACCENT_FROM_TEXT && told_from_text(c(rgb), text), "#{rgb:06x}");
        }
        // Dark saturated accents typed on a light theme end up a colour clear enough to be told from its text, never
        // a near-black, whether the text is near-black (Bref Light) or a dark grey a near-black could pass
        // (Gruvbox Light, Catppuccin Latte).
        for (theme, accent) in ["Bref Light", "Gruvbox Light", "Catppuccin Latte"].iter().flat_map(|th| ["#400000", "#000040", "#2a0000", "#402000", "#003040"].map(|a| (*th, a))) {
            let t = look(&format!("theme={theme}\naccent={accent}\n"));
            assert!(told_from_text(t.accent, t.text) && chroma(t.accent) > 0.2 && luminance(t.accent) >= 0.02, "{theme} {accent}: shown {}", hex(t.accent));
        }
        // A hued accent is never turned into black or white while a shade of its hue fits.
        for (name, prefs) in looks().into_iter().filter(|l| l.1.accent_rgb().is_some_and(|rgb| chroma(Hsla::from(gpui::rgb(rgb))) > 0.2)) {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            assert!(chroma(t.accent) > 0.05, "{name}: shown as the colourless {}", hex(t.accent));
        }
        // A grey accent: strings and numbers still differ from the text and from each other.
        for (name, _) in THEMES {
            let t = look(&format!("theme={name}\naccent=#808080\n"));
            assert!(t.string != t.text && t.number != t.text && t.string != t.number, "{name}");
        }
    }

    /// The settings row speaks when the accent shown is visibly not the one typed, not for the usual shift.
    #[test]
    fn a_visible_move_is_said() {
        let c = |rgb: u32| Hsla::from(gpui::rgb(rgb));
        // Much darker: said. A step darker, as every theme does: not said.
        assert!(visibly_moved(c(0xffff99), c(0x6b6b00)) && !visibly_moved(c(0x3e63dd), c(0x3a5cd0)));
        // The same lightness, made far more vivid or duller: said.
        assert!(visibly_moved(c(0x8a7f99), c(0x9b5cf0)) && visibly_moved(c(0xe5484d), c(0xa57a7c)));
        assert!(!visibly_moved(c(0x123456), c(0x123456)));
        // Only lighter, by less than 1.5:1, as a dark theme does to a pure red: not said, though less colourful.
        let red = c(0xff0000);
        assert!(!visibly_moved(red, Hsla { l: 0.6, ..red }) && contrast(red, Hsla { l: 0.6, ..red }) < 1.5);
        // An off-white darkened to a cream, its HSL saturation full on both sides and under 1.5:1: said.
        assert!(visibly_moved(c(0xfffaf0), c(0xffe9bd)) && contrast(c(0xfffaf0), c(0xffe9bd)) < 1.5);
    }


    /// A font change is a theme change: views compare themes to know whether to redraw.
    #[test]
    fn fonts_are_part_of_the_theme() {
        let theme = Theme::of(&Prefs::parse("theme=Bref Light\n"), WindowAppearance::Light);
        assert_eq!((theme.sans, theme.mono), crate::ui::assets::APP_FONTS);
        assert!(theme != Theme { sans: "Other", ..theme } && theme != Theme { mono: "Other", ..theme });
    }

    /// In each theme, secondary text, the accent (links, tags) and the title of a `[!TIP]`
    /// callout read: at least 4.5:1 (WCAG AA).
    #[test]
    fn every_theme_reads() {
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            // The window is cut into zones by `bg` and `panel` alone, with no line between them.
            assert!(contrast(t.bg, t.panel) >= 1.03, "{name}: bg and panel too close to tell the zones apart");
            assert!(contrast(t.soft, t.bg) >= 4.5 && contrast(t.soft, t.panel) >= 4.5, "{name}: soft");
            // The sheets (`bg`) lie on the ground: told apart, and the text, the secondary text and the accent
            // (rail, tabs) read on both.
            assert!(contrast(t.ground, t.bg) >= 1.08, "{name}: ground and sheet too close ({:.3})", contrast(t.ground, t.bg));
            for (what, fg) in [("text", t.text), ("soft", t.soft), ("accent", t.accent)] {
                assert!(contrast(fg, t.ground) >= 4.5, "{name}: {what} on the ground {:.2}", contrast(fg, t.ground));
            }
            assert!(contrast(t.accent, t.bg) >= 4.5, "{name}: accent");
            for h in HUES {
                let tint = Hsla { h, s: 0.7, l: 0.5, a: 1. };
                let under = blend(tint, t.bg, 0.1);
                assert!(contrast(legible(tint, under), under) >= 4.5, "{name}: panel {h}");
                // The label of a callout reads, and stays within a step of the body text.
                let label = contrast(t.callout_label(tint), under);
                assert!(label >= 4.5 && label <= contrast(t.text, under).max(4.5) + 1., "{name}: callout label {h} {label:.2}");
            }
        }
    }

    /// A kanban column (`code_bg`) stands out from the page, and a card (`bg`) from its column, in every theme.
    #[test]
    fn board_columns_stand_out() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            for look in [WindowAppearance::Light, WindowAppearance::Dark] {
                let t = Theme::of(&prefs, look);
                // A card is a `bg` sheet on the column: its edge is the column's own contrast. The check
                // box's mark (drawn in `bg`) reads on its `accent` fill.
                let (page, mark) = (contrast(t.code_bg, t.bg), contrast(t.bg, t.accent));
                if page < 1.05 || mark < 2.5 {
                    fails.push(format!("{name}: column on page {page:.2}, check mark on accent {mark:.2}"));
                }
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// `color` with its opacity, laid over `under`.
    fn over(color: Hsla, under: Hsla) -> Hsla {
        blend(Hsla { a: 1., ..color }, under, color.a)
    }

    /// Every pair of colors the views draw one on the other reads, in each theme: text at 4.5:1,
    /// lines that must be seen at 3:1. A view that puts a color on another background adds its pair here.
    #[test]
    fn every_pair_reads() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            let (picked, picked_panel) = (over(t.selection, t.bg), over(t.selection, t.panel));
            let mut pairs = vec![
                // Secondary text, and content that steps back (front matter, addresses, comments) in a code block too.
                ("soft/bg", t.soft, t.bg, 4.5),
                ("soft/panel", t.soft, t.panel, 4.5),
                ("soft/code", t.soft, t.code_bg, 4.5),
                // A selected row, a found passage, a commented passage: their text, and a key cap on the row.
                ("text/selection", t.text, picked, 4.5),
                ("text/selection panel", t.text, picked_panel, 4.5),
                ("text/key cap", t.text, over(t.panel.opacity(0.7), picked_panel), 4.5),
                // Links, tags, active icons: on the page, the panel and the selection.
                ("accent/bg", t.accent, t.bg, 4.5),
                ("accent/panel", t.accent, t.panel, 4.5),
                ("accent/selection", t.accent, picked, 4.5),
                ("accent/selection panel", t.accent, picked_panel, 4.5),
                // The selected row of the panel when it has not the focus.
                ("text/selection half", t.text, over(t.selection_idle(), t.panel), 4.5),
                ("accent/selection half", t.accent, over(t.selection_idle(), t.panel), 4.5),
                // Atelier: text on the ground, and the accent of an open pill (10 % over the ground or a sheet).
                ("text/ground", t.text, t.ground, 4.5),
                ("accent/ground", t.accent, t.ground, 4.5),
                ("accent/pill", t.accent, over(t.pill_tint(), t.bg), 4.5),
                // The calendar's today: the digit (drawn in `bg`) on its `accent` circle.
                ("bg/accent", t.bg, t.accent, 4.5),
                ("accent/pill ground", t.accent, over(t.pill_tint(), t.ground), 4.5),
                ("string/bg", t.string, t.bg, 4.5),
                ("string/code", t.string, t.code_bg, 4.5),
                ("number/bg", t.number, t.bg, 4.5),
                ("number/code", t.number, t.code_bg, 4.5),
                ("line/bg", t.line, t.bg, 3.),
                ("line/code", t.line, t.code_bg, 3.),
            ];
            for i in 0..HIGHLIGHTS.len() {
                pairs.push(("text/highlight", t.text, t.highlight(i), 4.5));
            }
            for h in HUES {
                pairs.push(("hue/panel", t.hue(h, t.panel), t.panel, 4.5));
            }
            for c in crate::logic::diagram::COLORS {
                pairs.push(("diagram/bg", legible(rgb(c).into(), t.bg), t.bg, 4.5));
            }
            for (what, fg, bg, min) in pairs {
                let got = contrast(fg, bg);
                if got < min {
                    fails.push(format!("{name}: {what} {got:.2}"));
                }
            }
        }
        assert!(fails.is_empty(), "{} pairs under the bar:\n{}", fails.len(), fails.join("\n"));
    }

    /// In each theme, a hovered surface shows on every background it can be over, is never the colour of a
    /// 1 px line, and a selected row hovered then pressed shows three different states.
    #[test]
    fn hover_and_pressed_show() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            let picked = over(t.selection, t.panel);
            for (what, under) in [("bg", t.bg), ("panel", t.panel), ("code", t.code_bg), ("selection", picked)] {
                let (hover, pressed) = (over(t.hover, under), over(t.pressed, under));
                if contrast(hover, under) < 1.05 || contrast(pressed, hover) < 1.03 {
                    fails.push(format!("{name}: hover or pressed invisible on {what}"));
                }
                if hover == t.border || pressed == t.border {
                    fails.push(format!("{name}: hover is the colour of a line on {what}"));
                }
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// In each theme, the open row of the panel (accent 10 %) shows on the sheet and is told from the
    /// selection.
    #[test]
    fn the_open_row_differs_from_the_selection() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            let (open, picked) = (over(t.pill_tint(), t.bg), over(t.selection, t.bg));
            if contrast(open, t.bg) < 1.03 {
                fails.push(format!("{name}: the open row does not show on the sheet ({:.3})", contrast(open, t.bg)));
            }
            if contrast(picked, open) < 1.02 {
                fails.push(format!("{name}: the selection is not told from the open row ({:.3})", contrast(picked, open)));
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// A commented passage shows on the sheet, the one under the caret shows more, and neither is taken for the selection.
    #[test]
    fn commented_passages_differ_from_the_selection() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            let tint = |on| over(crate::ui::widgets::passage_tint(t, on), t.bg);
            let (quiet, active, picked) = (tint(false), tint(true), over(t.selection, t.bg));
            let ratios = [("quiet/sheet", contrast(quiet, t.bg), 1.03), ("active/quiet", contrast(active, quiet), 1.03), ("active/selection", contrast(active, picked), 1.02)];
            for (what, got, least) in ratios {
                if got < least {
                    fails.push(format!("{name}: {what} {got:.3} < {least}"));
                }
            }
            for (what, color) in [("text", t.text), ("accent", t.accent)] {
                if contrast(color, active) < 4.5 {
                    fails.push(format!("{name}: {what} does not read on the active passage ({:.2})", contrast(color, active)));
                }
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// In each theme the sheet shows on the ground behind it, and text, secondary text and accent read on that ground.
    #[test]
    fn the_ground_shows_the_sheet_and_carries_text() {
        let mut fails = Vec::new();
        for (name, prefs) in looks() {
            let t = Theme::of(&prefs, WindowAppearance::Light);
            let line = format!("{name}: ground {} sheet {}", hex(t.ground), hex(t.bg));
            if contrast(t.ground, t.bg) < 1.03 {
                fails.push(format!("{line}: the sheet does not show on the ground ({:.3})", contrast(t.ground, t.bg)));
            }
            for (what, fg) in [("text", t.text), ("soft", t.soft), ("accent", t.accent)] {
                if contrast(fg, t.ground) < 4.5 {
                    fails.push(format!("{line}: {what} {:.2} on the ground", contrast(fg, t.ground)));
                }
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// At every opacity offered, down to the floor, over a white and over a black desktop, every theme's text still
    /// reads on the ground, and its secondary text stays a step under the text. Just under the floor, some theme fails.
    #[test]
    fn a_translucent_ground_still_reads() {
        // Percent by percent, as the settings page steps it (5 % at a time, kept to the hundredth).
        let check = |percent: u32| {
            let alpha = percent as f32 / 100.;
            let mut fails = Vec::new();
            for (name, prefs) in looks() {
                let t = Theme::of(&Prefs { background: "translucent".into(), opacity: alpha, ..prefs }, WindowAppearance::Light);
                assert_eq!(t.ground.a, alpha, "{name}: the ground carries the opacity");
                for desk in [hsla(0., 0., 1., 1.), hsla(0., 0., 0., 1.)] {
                    let seen = blend(Hsla { a: 1., ..t.ground }, desk, alpha);
                    let pill = blend(t.accent, seen, 0.1);
                    for (what, fg, under) in [("text", t.text, seen), ("soft", t.soft, seen), ("accent", t.accent, seen), ("accent in a pill", t.accent, pill)] {
                        if contrast(fg, under) < 4.5 {
                            fails.push(format!("{name} at {percent} % over {}: {what} {:.2}", hex(desk), contrast(fg, under)));
                        }
                    }
                }
                if t.soft == t.text {
                    fails.push(format!("{name} at {percent} %: no secondary text left"));
                }
            }
            fails
        };
        let floor = (Prefs::FLOOR * 100.).round() as u32;
        let fails: Vec<String> = (floor..=100).step_by(5).flat_map(check).collect();
        assert!(fails.is_empty(), "{}", fails.join("\n"));
        assert!(!check(floor - 5).is_empty(), "the floor could go lower");
    }

    #[test]
    fn hex_rounds_to_the_nearest_channel_on_edge_values() {
        let h = |h, s, l| hex(Hsla { h, s, l, a: 1. });
        assert_eq!(h(0., 0., 0.), "#000000");
        assert_eq!(h(0., 0., 1.), "#ffffff");
        assert_eq!(h(0.7, 0., 0.5), "#808080"); // 127.5 rounds up, not down to 7f
        assert_eq!(h(0., 1., 0.5), "#ff0000");
        assert_eq!(h(1., 1., 0.5), "#ff0000"); // hue 360 is hue 0
        assert_eq!(h(1. / 3., 1., 0.5), "#00ff00");
        assert_eq!(h(2. / 3., 1., 0.5), "#0000ff");
        assert_eq!(h(0., 1., 0.25), "#800000");
        assert_eq!(rgb8(Hsla { h: 0.3, s: 0.4, l: 0.5, a: 0.2 }), rgb8(Hsla { h: 0.3, s: 0.4, l: 0.5, a: 1. }));
    }

    #[test]
    fn every_callout_type_has_a_hue_of_the_recipe() {
        for label in ["[!note]", "[!TIP]", "[!success]", "[!important]", "[!warning]", "[!caution]", "[!danger]", "[!error]", "[!unknown]"] {
            assert!(HUES.contains(&callout_hue(label)), "{label}");
        }
    }

    #[test]
    fn page_width_follows_the_text_size() {
        assert_eq!(Page::Normal.measure(16.), px(720.));
        assert_eq!(Page::Normal.measure(32.), px(1440.));
        assert!(Page::Narrow.measure(16.) < Page::Normal.measure(16.) && Page::Normal.measure(16.) < Page::Wide.measure(16.));
        assert!(Page::Wide.measure(16.) < Page::Full.measure(16.));
        // Keys are read back; an unknown or missing key means the default choice.
        assert!(Page::ALL.into_iter().all(|p| Page::of(p.key()) == p) && Wide::ALL.into_iter().all(|w| Wide::of(w.key()) == w));
        assert_eq!((Page::of(""), Page::of("?"), Wide::of(""), Wide::of("?")), (Page::Normal, Page::Normal, Wide::Centered, Wide::Centered));
    }
}
