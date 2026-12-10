//! gotigin.com — company / house-mark Makepad scrolling SPA.
//!
//! One Hosting tree: this wasm home + `/privacy` `/terms` `/about` `/help` …
//! HTML (from `docs/legal/`). Same-site nav replaces the current tab
//! (`OpenUrlInPlace::Yes`). External brand sites open in a new tab.

pub use makepad_widgets;

use makepad_widgets::*;
use makepad_widgets::makepad_platform::event::TouchState;
use std::collections::HashSet;

mod locale;

#[path = "../../_shared/i18n/site_i18n.rs"]
mod site_i18n;

use site_i18n::{FitSizes, ScriptGroup, SiteLang};

app_main!(App);

include!("ui.rs");

const PUBLIC_HOST: &str = "https://gotigin.com";

const PRIVACY_PATH: &str = "/privacy";
const TERMS_PATH: &str = "/terms";
const CANCELLATION_PATH: &str = "/cancellation";
const ABOUT_PATH: &str = "/about";
const HELP_PATH: &str = "/help";
const SUPPORT_PATH: &str = "/support";
const DELETION_PATH: &str = "/data-deletion";
const COOKIES_PATH: &str = "/cookies";
const SECURITY_PATH: &str = "/security";
const HOME_PATH: &str = "/";
const ACCOUNT_PATH: &str = "/account";

const KUMKAJ_URL: &str = "https://kumkaj.com";
const WADHU_URL: &str = "https://wadhu.com";
const GHALBOL_URL: &str = "https://ghalbol.com";
const KHAYNJO_URL: &str = "https://khaynjo.com";
const MOKLANJO_URL: &str = "https://moklanjo.com";
const KIRANO_URL: &str = "https://kirano.shop";
const TABIYAT_URL: &str = "https://tabiyat.shop";
const CONNECT_URL: &str = "https://connect.wadhu.com/";
const MAILTO: &str = "mailto:support@gotigin.com";

// Window-width breakpoints used by apply_responsive (see Tier):
//   <480 Phone, <720 Narrow, <1024 Tablet, >=1600 and tall → Wide, else Desk.
//   <720  brand heads, Kumkaj pairs, page pairs, and Ghal Bol stack.
//   <960  top nav is a Menu drawer (not wrapped chips); company cards stack.
//   <1140 Wadhu's three products stack.
//   Company action rows wrap on their own at any width.
const BRAND_HEAD_ROW_FROM: f64 = 720.0;
const PAIR_ROW_FROM: f64 = 720.0;
const COMPANY_ROW_FROM: f64 = 960.0;
const WADHU_ROW_FROM: f64 = 1140.0;
const NAV_INLINE_FROM: f64 = 960.0;
const MIN_WIDTH: f64 = 320.0;
const MAX_CONTENT: f64 = 1120.0;
const MAX_CONTENT_WIDE: f64 = 1320.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tier {
    Phone,
    Narrow,
    Tablet,
    Desk,
    Wide,
}

impl Tier {
    fn from_size(w: f64, h: f64) -> Self {
        if w < 480.0 {
            Self::Phone
        } else if w < 720.0 {
            Self::Narrow
        } else if w < 1024.0 {
            Self::Tablet
        } else if w >= 1600.0 && h >= 900.0 {
            Self::Wide
        } else {
            Self::Desk
        }
    }

    fn max_content(self) -> f64 {
        if self == Self::Wide {
            MAX_CONTENT_WIDE
        } else {
            MAX_CONTENT
        }
    }

    fn side_pad(self) -> f64 {
        match self {
            Self::Phone => 16.0,
            Self::Narrow => 24.0,
            Self::Tablet => 40.0,
            Self::Desk | Self::Wide => 64.0,
        }
    }

    fn band_pad_v(self) -> f64 {
        match self {
            Self::Phone => 40.0,
            Self::Narrow => 52.0,
            _ => 72.0,
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    laid_out: Option<(Tier, i64, i64)>,
    #[rust]
    nav_open: bool,
    /// Language the page shows (`#l=` from lang-nav.js), its packs, and which
    /// widget shows which `locale::EN` key.
    #[rust]
    lang: SiteLang,
    /// The inline nav row, in the language shown, would squeeze the brand
    /// (`measure_top_bar`): the bar uses the Menu drawer at any width.
    #[rust]
    nav_too_wide: bool,
    /// Sizes the fit pass set on the company id lines (`fit_ids`).
    #[rust]
    fit_sizes: FitSizes,
    /// Draws left in which `fit_ids` measures again (script faces and the
    /// layout settle a few frames after a language or width change).
    #[rust]
    fit_frames: u16,
    /// Redraw on the next frame (`redraw_fitted`).
    #[rust]
    redraw_next_frame: bool,
    /// Signed-in initials from `#auth=XX` (firebase-init.js), if any. The
    /// Login button shows them instead of the word.
    #[rust]
    auth_chip_label: Option<String>,
}

/// Draws `fit_ids` keeps measuring after a language or width change.
const FIT_FRAMES: u16 = 30;

/// Company id lines and the phone number: one token each, so on a narrow
/// card they shrink to one line (down to `site_i18n::FIT_MIN_SCALE`) rather
/// than break inside ("UDYAM-GJ-20-" / "0301312", "U62011GJ2026PTC1796" / "60").
const ID_LINES: [&[LiveId]; 10] = [
    ids!(id_cin),
    ids!(id_udyam),
    ids!(id_duns),
    ids!(id_pan),
    ids!(id_tan),
    ids!(id_gstin),
    ids!(id_dpiit),
    ids!(id_shops),
    ids!(id_support_mail),
    ids!(id_phone),
];

/// Font files that draw a script's copy (crate-relative) — the `Ui*`
/// families in `ui.rs`. Latin languages keep each widget's own family;
/// the coverage test still checks those packs against IBM Plex.
pub fn script_font_files(group: ScriptGroup) -> Vec<&'static str> {
    const PLEX: &str = "resources/fonts/IBMPlexSans-Text.ttf";
    let script = match group {
        ScriptGroup::Latin | ScriptGroup::Cyrillic | ScriptGroup::Greek => None,
        ScriptGroup::Devanagari => Some("resources/fonts/NotoSansDevanagari-Regular.ttf"),
        ScriptGroup::Bengali => Some("resources/fonts/NotoSansBengali-Regular.ttf"),
        ScriptGroup::Gurmukhi => Some("resources/fonts/NotoSansGurmukhi-Regular.ttf"),
        ScriptGroup::Gujarati => Some("resources/fonts/NotoSansGujarati-Regular.ttf"),
        ScriptGroup::Oriya => Some("resources/fonts/NotoSansOriya-Regular.ttf"),
        ScriptGroup::Tamil => Some("resources/fonts/NotoSansTamil-Regular.ttf"),
        ScriptGroup::Telugu => Some("resources/fonts/NotoSansTelugu-Regular.ttf"),
        ScriptGroup::Kannada => Some("resources/fonts/NotoSansKannada-Regular.ttf"),
        ScriptGroup::Malayalam => Some("resources/fonts/NotoSansMalayalam-Regular.ttf"),
        ScriptGroup::Sinhala => Some("resources/fonts/NotoSansSinhala-Regular.ttf"),
        ScriptGroup::Arabic => Some("resources/fonts/NotoSansArabic-Regular.ttf"),
        ScriptGroup::Hebrew => Some("resources/fonts/NotoSansHebrew-Regular.ttf"),
        ScriptGroup::Thaana => Some("resources/fonts/NotoSansThaana-Regular.ttf"),
        ScriptGroup::Tibetan => Some("resources/fonts/NotoSerifTibetan-Regular.ttf"),
        ScriptGroup::OlChiki => Some("resources/fonts/NotoSansOlChiki-Regular.ttf"),
        ScriptGroup::MeeteiMayek => Some("resources/fonts/NotoSansMeeteiMayek-Regular.ttf"),
        ScriptGroup::Thai => Some("resources/fonts/NotoSansThai-Regular.ttf"),
        ScriptGroup::Lao => Some("resources/fonts/NotoSansLao-Regular.ttf"),
        ScriptGroup::Khmer => Some("resources/fonts/NotoSansKhmer-Regular.ttf"),
        ScriptGroup::Myanmar => Some("resources/fonts/NotoSansMyanmar-Regular.ttf"),
        ScriptGroup::Ethiopic => Some("resources/fonts/NotoSansEthiopic-Regular.ttf"),
        ScriptGroup::Armenian => Some("resources/fonts/NotoSansArmenian-Regular.ttf"),
        ScriptGroup::Georgian => Some("resources/fonts/NotoSansGeorgian-Regular.ttf"),
        ScriptGroup::CjkSc => Some("resources/fonts/SiteCJK-SC.otf"),
        ScriptGroup::CjkTc => Some("resources/fonts/SiteCJK-TC.otf"),
        ScriptGroup::CjkJp => Some("resources/fonts/SiteCJK-JP.otf"),
        ScriptGroup::CjkKr => Some("resources/fonts/SiteCJK-KR.otf"),
        ScriptGroup::LatinExt => Some("resources/fonts/NotoSans-Regular.ttf"),
    };
    let mut files = vec![PLEX];
    files.extend(script);
    files
}

/// Font files that draw a script's bold copy (headings, nav): the `Ui*Bold`
/// families in `ui.rs` where the site has one (`ScriptGroup::bold_proto_id`),
/// else the regular files.
pub fn script_bold_font_files(group: ScriptGroup) -> Vec<&'static str> {
    const PLEX_SEMIBOLD: &str = "resources/fonts/IBMPlexSans-SemiBold.ttf";
    match group {
        ScriptGroup::Cyrillic | ScriptGroup::Greek => vec![PLEX_SEMIBOLD],
        ScriptGroup::LatinExt => vec![PLEX_SEMIBOLD, "resources/fonts/NotoSans-SemiBold.ttf"],
        other => script_font_files(other),
    }
}

/// Makepad language chip → `#lang` (lang-nav.js opens the 115-language picker).
fn open_lang_picker(cx: &mut Cx) {
    #[cfg(target_arch = "wasm32")]
    {
        let mut url = "#lang".to_string();
        if let OsType::Web(page) = cx.os_type() {
            if let Some(lang) = site_i18n::lang_from_hash(&page.hash) {
                url.push_str(&format!("&l={lang}"));
            }
        }
        cx.open_url(&url, OpenUrlInPlace::Yes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        log!("language picker is web-only");
    }
}

/// Signed-in Login chip → `#authmenu` (auth-nav.js Account / Sign out menu).
fn open_auth_menu(cx: &mut Cx) {
    #[cfg(target_arch = "wasm32")]
    {
        let mut url = "#authmenu".to_string();
        if let OsType::Web(page) = cx.os_type() {
            if let Some(lang) = site_i18n::lang_from_hash(&page.hash) {
                url.push_str(&format!("&l={lang}"));
            }
            if let Some(label) = auth_label_from_hash(&page.hash) {
                // Chip labels are initials (A–Z / digits); keep the hash readable.
                url.push_str("&auth=");
                for c in label.chars() {
                    if c.is_ascii_alphanumeric() {
                        url.push(c);
                    }
                }
            }
        }
        cx.open_url(&url, OpenUrlInPlace::Yes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        log!("auth menu is web-only");
    }
}

/// Hash segments (`#l=hi`, `#auth=XX`, `#l=hi&auth=XX`). `auth=` is the
/// signed-in bridge from firebase-init.js (Makepad cannot use web-sys).
fn hash_segments(hash: &str) -> impl Iterator<Item = &str> {
    hash.trim_start_matches('#')
        .split('&')
        .map(str::trim)
        .filter(|p| !p.is_empty())
}

/// Initials / label from `#auth=XX` (set by firebase-init.js).
fn auth_label_from_hash(hash: &str) -> Option<String> {
    for part in hash_segments(hash) {
        let Some(raw) = part
            .strip_prefix("auth=")
            .or_else(|| part.strip_prefix("AUTH="))
        else {
            continue;
        };
        let label = percent_decode(raw);
        let label = label.trim().to_string();
        if !label.is_empty() {
            return Some(label);
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = |c: u8| -> Option<u8> {
                match c {
                    b'0'..=b'9' => Some(c - b'0'),
                    b'a'..=b'f' => Some(c - b'a' + 10),
                    b'A'..=b'F' => Some(c - b'A' + 10),
                    _ => None,
                }
            };
            if let (Some(a), Some(b)) = (h(bytes[i + 1]), h(bytes[i + 2])) {
                out.push((a << 4) | b);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_auth_chip_label(cx: &Cx) -> Option<String> {
    let OsType::Web(page) = cx.os_type() else {
        return None;
    };
    auth_label_from_hash(&page.hash)
}

fn open_site(cx: &mut Cx, url: &str) {
    // Same-tab navigation for gotigin.com paths (legal HTML + home).
    #[cfg(target_arch = "wasm32")]
    {
        cx.open_url(url, OpenUrlInPlace::Yes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        open_external(cx, url);
    }
}

fn open_external(cx: &mut Cx, url: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        cx.open_url(url, OpenUrlInPlace::No);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cx;
        #[cfg(target_os = "windows")]
        let spawned = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
        #[cfg(target_os = "macos")]
        let spawned = std::process::Command::new("open").arg(url).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let spawned = std::process::Command::new("xdg-open").arg(url).spawn();
        if let Err(err) = spawned {
            log!("could not open {url}: {err}");
        }
    }
}

impl App {
    /// Site copy for `key` in the language the page shows.
    fn tr(&self, key: &str) -> String {
        self.lang.text(key, locale::en(key))
    }

    /// Language named by the URL hash (`#l=hi`, written by lang-nav.js), or
    /// `SITE_LANG=hi` for a native preview.
    fn hash_lang(cx: &Cx) -> Option<&'static str> {
        if let OsType::Web(page) = cx.os_type() {
            return site_i18n::lang_from_hash(&page.hash);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::env::var("SITE_LANG")
                .ok()
                .and_then(|c| site_i18n::language_by_code(&c))
                .map(|l| l.code)
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// Widgets painted from code (Menu/Close, the language code chip). The
    /// walker must not key them — their text changes at run time.
    fn code_skip(&self, cx: &mut Cx) -> HashSet<WidgetUid> {
        let mut skip = HashSet::new();
        for path in [ids!(nav_toggle), ids!(nav_lang), ids!(nav_login)] {
            skip.insert(self.ui.widget(cx, path).widget_uid());
        }
        skip
    }

    fn paint_nav_toggle(&mut self, cx: &mut Cx) {
        let label = if self.nav_open {
            self.tr("close")
        } else {
            self.tr("menu")
        };
        self.ui.button(cx, ids!(nav_toggle)).set_text(cx, &label);
    }

    /// Top-bar language chip shows the language in use (`HI`, `UR`, `EN`).
    fn paint_lang_chip(&mut self, cx: &mut Cx) {
        let code = if self.lang.wanted.is_empty() {
            "en".to_string()
        } else {
            self.lang.wanted.clone()
        };
        self.ui
            .button(cx, ids!(nav_lang))
            .set_text(cx, &code.to_uppercase());
    }

    /// Login chip: "Login" while signed out. While signed in, hide this chip —
    /// auth-nav.js draws the profile avatar alone (no "MB" next to the photo).
    /// `#auth=XX` still marks the session for hash bridges.
    fn paint_nav_login(&mut self, cx: &mut Cx) {
        let next = read_auth_chip_label(cx);
        let changed = next != self.auth_chip_label;
        self.auth_chip_label = next.clone();
        let signed_in = next.is_some();
        self.ui.button(cx, ids!(nav_login)).set_visible(cx, !signed_in);
        if !signed_in {
            self.ui
                .button(cx, ids!(nav_login))
                .set_text(cx, &self.tr("login"));
        }
        if changed {
            // Chip shown/hidden: the bar measures and lays out again.
            self.laid_out = None;
            self.apply_responsive(cx);
            self.redraw_fitted(cx);
        }
    }

    /// Startup / hashchange: follow the picker's choice.
    fn sync_lang(&mut self, cx: &mut Cx) {
        let want = Self::hash_lang(cx).unwrap_or("en");
        if self.lang.last_hash_lang.as_deref() == Some(want) {
            return;
        }
        self.lang.last_hash_lang = Some(want.to_string());
        if let Some(table) = self.lang.want(want) {
            self.fetch_pack(cx, table);
        } else {
            self.apply_lang(cx);
        }
        self.paint_lang_chip(cx);
    }

    /// `/i18n/<code>.tsv` next to the wasm (staged from `translations/`);
    /// native reads the crate's file.
    fn fetch_pack(&mut self, cx: &mut Cx, table: String) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("translations")
                .join(format!("{table}.tsv"));
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    self.lang.insert_pack(&table, &text);
                    self.apply_lang(cx);
                }
                Err(err) => log!("gotigin-website: {}: {err}", path.display()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let id = LiveId::unique();
            cx.http_request(
                id,
                HttpRequest::new(site_i18n::pack_web_path(&table), HttpMethod::GET),
            );
            self.lang.set_pending(id, table);
        }
    }

    fn handle_lang_responses(&mut self, cx: &mut Cx, responses: &NetworkResponsesEvent) {
        for response in responses {
            let (request_id, body) = match response {
                NetworkResponse::HttpResponse { request_id, response } => (
                    *request_id,
                    (200..300)
                        .contains(&response.status_code)
                        .then(|| response.body.clone())
                        .flatten(),
                ),
                NetworkResponse::HttpError { request_id, .. } => (*request_id, None),
                _ => continue,
            };
            if self.lang.take_response(request_id, body.as_deref()) {
                self.apply_lang(cx);
            }
        }
    }

    /// Show the wanted language everywhere once its pack is here.
    fn apply_lang(&mut self, cx: &mut Cx) {
        let lang = self.lang.wanted.clone();
        if lang.is_empty() || !self.lang.has_pack(&lang) {
            return;
        }
        let font = site_i18n::script_family(cx, &self.ui, site_i18n::script_group(&lang));
        let rtl = site_i18n::is_rtl(&lang);
        let skip = self.code_skip(cx);
        let ui = self.ui.clone();
        self.lang
            .apply(cx, &ui, &lang, &locale::key_for, &locale::en, font.as_ref(), &skip);
        let toggle = self.ui.widget(cx, ids!(nav_toggle));
        self.lang.style_widget(&toggle, font.as_ref(), rtl);
        self.paint_nav_toggle(cx);
        self.paint_lang_chip(cx);
        self.paint_nav_login(cx);
        // The rows of brand names follow the page's side, like the copy
        // around them, in a right-to-left language.
        for path in [ids!(brands_title), ids!(close_brands_title)] {
            if let Some(mut row) = self.ui.view(cx, path).borrow_mut() {
                row.layout.align.x = if rtl { 1.0 } else { 0.0 };
            }
        }
        self.ui
            .window(cx, ids!(main_window))
            .set_title(cx, &self.tr("window_title"));
        // New words: the nav and the id lines measure again.
        self.fit_frames = FIT_FRAMES;
        self.measure_top_bar(cx);
        self.ui.redraw(cx);
    }

    fn site_url(cx: &Cx, path: &str) -> String {
        if matches!(cx.os_type(), OsType::Web(_)) {
            path.to_string()
        } else {
            format!("{PUBLIC_HOST}{path}")
        }
    }

    fn apply_responsive(&mut self, cx: &mut Cx) {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 || size.y < 1.0 {
            return;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let tier = Tier::from_size(layout_w, size.y);
        let key = (tier, layout_w.round() as i64, size.y.round() as i64);
        if self.laid_out == Some(key) {
            return;
        }
        self.laid_out = Some(key);
        // New widths: the id lines measure again on the next draws.
        self.fit_frames = FIT_FRAMES;

        let min_side = tier.side_pad();
        let side = min_side.max((layout_w - tier.max_content()) / 2.0);
        let pad_v = tier.band_pad_v();
        let band_pad = Inset {
            left: side,
            right: side,
            top: pad_v,
            bottom: pad_v,
        };

        for path in [
            ids!(hero),
            ids!(promise),
            ids!(tech),
            ids!(brands),
            ids!(trust),
            ids!(company),
            ids!(closing),
        ] {
            if let Some(mut view) = self.ui.view(cx, path).borrow_mut() {
                view.layout.padding = band_pad;
            }
        }

        let nav_inline = layout_w >= NAV_INLINE_FROM && !self.nav_too_wide;
        if nav_inline {
            self.nav_open = false;
        }
        if let Some(mut bar) = self.ui.view(cx, ids!(top)).borrow_mut() {
            let pad = if tier == Tier::Phone { 12.0 } else { 20.0 };
            bar.layout.padding = Inset {
                left: pad,
                right: pad,
                top: 12.0,
                bottom: 12.0,
            };
            // Desk: [chrome | chips] on one row. Phone: chrome on top, drawer under.
            bar.layout.flow = if nav_inline { Flow::right() } else { Flow::Down };
            bar.layout.spacing = if nav_inline { 10.0 } else { 8.0 };
        }
        if let Some(mut chrome) = self.ui.view(cx, ids!(top_chrome)).borrow_mut() {
            chrome.walk.width = Size::fill();
        }
        self.ui
            .button(cx, ids!(nav_toggle))
            .set_visible(cx, !nav_inline);
        self.paint_nav_toggle(cx);
        let show_nav = nav_inline || self.nav_open;
        self.ui.view(cx, ids!(nav_row)).set_visible(cx, show_nav);
        if let Some(mut nav) = self.ui.view(cx, ids!(nav_row)).borrow_mut() {
            nav.layout.flow = if nav_inline {
                Flow::right()
            } else {
                Flow::Down
            };
            nav.walk.width = if nav_inline {
                Size::fit()
            } else {
                Size::fill()
            };
            nav.layout.padding.bottom = 0.0;
        }

        let head_row = layout_w >= BRAND_HEAD_ROW_FROM;
        for head_id in [ids!(kumkaj_head_bar), ids!(wadhu_head_bar), ids!(ghalbol_head_bar)] {
            if let Some(mut head) = self.ui.view(cx, head_id).borrow_mut() {
                head.layout.flow = if head_row { Flow::right() } else { Flow::Down };
                head.layout.align.y = if head_row { 0.5 } else { 0.0 };
            }
        }

        let pair = if layout_w >= PAIR_ROW_FROM {
            Flow::right()
        } else {
            Flow::Down
        };
        let company_flow = if layout_w >= COMPANY_ROW_FROM {
            Flow::right()
        } else {
            Flow::Down
        };
        let wadhu_flow = if layout_w >= WADHU_ROW_FROM {
            Flow::right()
        } else {
            Flow::Down
        };
        for row_id in [
            ids!(kumkaj_row),
            ids!(kumkaj_row2),
            ids!(ghalbol_row),
            ids!(promise_row),
            ids!(promise_row2),
            ids!(tech_row),
            ids!(trust_row),
            ids!(trust_row2),
            ids!(trust_row3),
            ids!(trust_row4),
        ] {
            if let Some(mut row) = self.ui.view(cx, row_id).borrow_mut() {
                row.layout.flow = pair;
            }
        }
        for row_id in [ids!(company_row), ids!(company_row2)] {
            if let Some(mut row) = self.ui.view(cx, row_id).borrow_mut() {
                row.layout.flow = company_flow;
            }
        }
        if let Some(mut row) = self.ui.view(cx, ids!(wadhu_row)).borrow_mut() {
            row.layout.flow = wadhu_flow;
        }

        let (hero_px, sub_px, lede_px) = match tier {
            Tier::Phone => (32.0, 22.0, 16.0),
            Tier::Narrow => (36.0, 24.0, 17.0),
            _ => (46.0, 28.0, 19.0),
        };
        Self::set_md_size(cx, &self.ui, ids!(hero_title), hero_px);
        for id in [
            ids!(hero_slogan),
            ids!(promise_title),
            ids!(tech_title),
            ids!(brands_t1),
            ids!(brands_t2),
            ids!(brands_t3),
            ids!(trust_title),
            ids!(company_title),
            ids!(close_title),
        ] {
            Self::set_md_size(cx, &self.ui, id, sub_px);
        }
        for id in [
            ids!(hero_lede),
            ids!(promise_lede),
            ids!(tech_lede),
            ids!(company_lede),
            ids!(close_lede),
        ] {
            Self::set_md_size(cx, &self.ui, id, lede_px);
        }
    }

    /// Whether the inline nav row leaves the brand its own width in the
    /// language shown; when it does not, the bar switches to the Menu drawer
    /// (Georgian labels at 1280 px squeezed "Gotigin" to a sliver). Widths
    /// are measured in the face each part draws with; script faces arrive a
    /// few frames late, so Draw measures again. Re-lays out only on a change.
    fn measure_top_bar(&mut self, cx: &mut Cx) {
        let size = self.ui.window(cx, ids!(main_window)).get_inner_size(cx);
        if size.x < 1.0 || size.y < 1.0 {
            return;
        }
        let layout_w = size.x.max(MIN_WIDTH);
        let ui = self.ui.clone();
        // A button's text width plus its own side padding.
        let button_w = |cx: &mut Cx, path: &[LiveId], side_pad: f64| -> f64 {
            let text = ui.widget(cx, path).text();
            match ui.button(cx, path).borrow() {
                Some(b) => site_i18n::text_width(cx, &b.draw_text, &text) + side_pad,
                None => 0.0,
            }
        };
        // Brand: 40 px mark, 10 px gap, the name with its 2 + 4 px padding.
        let brand = 40.0 + 10.0 + button_w(cx, ids!(brand_home), 6.0);
        let mut parts = Vec::new();
        for path in [
            ids!(nav_home),
            ids!(nav_about),
            ids!(nav_privacy),
            ids!(nav_terms),
            ids!(nav_cancellation),
            ids!(nav_deletion),
            ids!(nav_help),
            ids!(nav_support),
            ids!(nav_lang),
        ] {
            parts.push(button_w(cx, path, 20.0));
        }
        // Signed-out Login chip, or signed-in HTML avatar slot (same footprint).
        if self.auth_chip_label.is_some() {
            parts.push(44.0);
        } else {
            parts.push(button_w(cx, ids!(nav_login), 20.0));
        }
        parts.push(44.0); // GitHub mark
        let nav: f64 = parts.iter().sum::<f64>() + 6.0 * (parts.len() as f64 - 1.0);
        // Bar padding 20 + 20, 10 px between brand and nav, 16 px to breathe.
        let need = 40.0 + brand + 10.0 + nav + 16.0;
        let too_wide = need > layout_w;
        if too_wide != self.nav_too_wide {
            self.nav_too_wide = too_wide;
            self.laid_out = None;
            self.apply_responsive(cx);
            self.redraw_fitted(cx);
        }
    }

    /// Redraw after a measure pass changed the page. A redraw asked for while
    /// the page draws (`Event::Draw`, where the passes measure) is dropped by
    /// Makepad, so the Georgian Menu bar stayed off screen until a scroll:
    /// redraw on the next frame as well.
    fn redraw_fitted(&mut self, cx: &mut Cx) {
        self.ui.redraw(cx);
        self.redraw_next_frame = true;
        let _ = cx.new_next_frame();
    }

    /// Fit each company id line on one line of its card (`ID_LINES`).
    /// Runs on draws while `fit_frames` lasts: widths are known after a draw.
    fn fit_ids(&mut self, cx: &mut Cx) {
        if self.fit_frames == 0 {
            return;
        }
        self.fit_frames -= 1;
        let mut changed = false;
        for path in ID_LINES {
            let line = self.ui.widget(cx, path);
            let w = line.area().rect(cx).size.x;
            if w > 1.0 {
                changed |= site_i18n::fit_markdown(
                    cx,
                    &line,
                    w,
                    site_i18n::Fit::Line,
                    &mut self.fit_sizes,
                );
            }
        }
        if changed {
            self.redraw_fitted(cx);
        }
    }

    fn set_md_size(cx: &mut Cx, ui: &WidgetRef, id: &[LiveId], size: f64) {
        if let Some(mut md) = ui.markdown(cx, id).borrow_mut() {
            let px = size as f32;
            md.font_size = px;
            md.text_style_normal.font_size = px;
            md.text_style_bold.font_size = px;
            md.draw_text.text_style.font_size = px;
            md.redraw(cx);
        }
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.ui
            .window(cx, ids!(main_window))
            .set_title(cx, &self.tr("window_title"));
        self.apply_responsive(cx);
        // `#l=<code>` from lang-nav.js (or SITE_LANG natively): fetch that pack.
        self.sync_lang(cx);
        self.paint_nav_login(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(nav_toggle)).clicked(actions) {
            self.nav_open = !self.nav_open;
            self.laid_out = None;
            self.apply_responsive(cx);
            return;
        }

        let mut close_nav = false;
        if self.ui.button(cx, ids!(nav_home)).clicked(actions)
            || self.ui.button(cx, ids!(brand_home)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, HOME_PATH));
        }

        if self.ui.button(cx, ids!(nav_privacy)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_privacy)).clicked(actions)
            || self.ui.button(cx, ids!(foot_privacy)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, PRIVACY_PATH));
        }
        if self.ui.button(cx, ids!(nav_terms)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_terms)).clicked(actions)
            || self.ui.button(cx, ids!(foot_terms)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, TERMS_PATH));
        }
        if self.ui.button(cx, ids!(nav_cancellation)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_cancellation)).clicked(actions)
            || self.ui.button(cx, ids!(foot_cancellation)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, CANCELLATION_PATH));
        }
        if self.ui.button(cx, ids!(nav_deletion)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_deletion)).clicked(actions)
            || self.ui.button(cx, ids!(foot_deletion)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, DELETION_PATH));
        }
        if self.ui.button(cx, ids!(nav_about)).clicked(actions)
            || self.ui.button(cx, ids!(cta_about_full)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_about)).clicked(actions)
            || self.ui.button(cx, ids!(foot_about)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, ABOUT_PATH));
        }
        if self.ui.button(cx, ids!(nav_help)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_help)).clicked(actions)
            || self.ui.button(cx, ids!(foot_help)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, HELP_PATH));
        }
        if self.ui.button(cx, ids!(nav_support)).clicked(actions)
            || self.ui.button(cx, ids!(cta_contact)).clicked(actions)
            || self.ui.button(cx, ids!(open_pol_support)).clicked(actions)
            || self.ui.button(cx, ids!(foot_support)).clicked(actions)
        {
            close_nav = true;
            open_site(cx, &Self::site_url(cx, SUPPORT_PATH));
        }
        if self.ui.button(cx, ids!(nav_login)).clicked(actions) {
            close_nav = true;
            if self.auth_chip_label.is_some() {
                open_auth_menu(cx);
            } else {
                open_site(cx, &Self::site_url(cx, ACCOUNT_PATH));
            }
        }
        if self.ui.button(cx, ids!(open_nav_github)).clicked(actions)
            || self.ui.button(cx, ids!(open_github_pubs)).clicked(actions)
        {
            close_nav = true;
            open_external(cx, "https://github.com/gotigin");
        }
        // Language chip: shows the code (`EN`, `HI`, `UR`) and opens the HTML
        // 115-language picker via `#lang` (lang-nav.js on the wasm shell).
        if self.ui.button(cx, ids!(nav_lang)).clicked(actions) {
            close_nav = true;
            open_lang_picker(cx);
        }
        if close_nav && self.nav_open {
            self.nav_open = false;
            self.laid_out = None;
            self.apply_responsive(cx);
        }
        if self.ui.button(cx, ids!(open_pol_cookies)).clicked(actions)
            || self.ui.button(cx, ids!(foot_cookies)).clicked(actions)
        {
            open_site(cx, &Self::site_url(cx, COOKIES_PATH));
        }
        if self.ui.button(cx, ids!(open_pol_security)).clicked(actions)
            || self.ui.button(cx, ids!(foot_security)).clicked(actions)
        {
            open_site(cx, &Self::site_url(cx, SECURITY_PATH));
        }
        if self.ui.button(cx, ids!(open_mail)).clicked(actions) {
            open_external(cx, MAILTO);
        }

        if self.ui.button(cx, ids!(open_kumkaj)).clicked(actions) {
            open_external(cx, KUMKAJ_URL);
        }
        if self.ui.button(cx, ids!(open_wadhu)).clicked(actions)
            || self.ui.button(cx, ids!(open_sms)).clicked(actions)
            || self.ui.button(cx, ids!(open_relay)).clicked(actions)
        {
            open_external(cx, WADHU_URL);
        }
        if self.ui.button(cx, ids!(open_ghalbol)).clicked(actions)
            || self.ui.button(cx, ids!(open_ghalbol_app)).clicked(actions)
        {
            open_external(cx, GHALBOL_URL);
        }
        if self.ui.button(cx, ids!(open_khaynjo)).clicked(actions) {
            open_external(cx, KHAYNJO_URL);
        }
        if self.ui.button(cx, ids!(open_moklanjo)).clicked(actions) {
            open_external(cx, MOKLANJO_URL);
        }
        if self.ui.button(cx, ids!(open_kirano)).clicked(actions) {
            open_external(cx, KIRANO_URL);
        }
        if self.ui.button(cx, ids!(open_tabiyat)).clicked(actions) {
            open_external(cx, TABIYAT_URL);
        }
        if self.ui.button(cx, ids!(open_connect)).clicked(actions) {
            open_external(cx, CONNECT_URL);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if let Event::NetworkResponses(responses) = event {
            self.handle_lang_responses(cx, responses);
        }
        // Phone Menu drawer: press outside the top bar (+ open drawer) closes it.
        if self.nav_open {
            let abs = match event {
                Event::MouseDown(e) if e.button.is_primary() => Some(e.abs),
                Event::TouchUpdate(e) => e.touches.iter().find_map(|t| {
                    if matches!(t.state, TouchState::Start) {
                        Some(t.abs)
                    } else {
                        None
                    }
                }),
                _ => None,
            };
            if let Some(abs) = abs {
                let top = self.ui.view(cx, ids!(top)).area().rect(cx);
                if top.size.x > 0.0 && top.size.y > 0.0 && !top.contains(abs) {
                    self.nav_open = false;
                    self.laid_out = None;
                    self.apply_responsive(cx);
                }
            }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        match event {
            Event::Startup => {
                self.apply_responsive(cx);
                self.paint_nav_login(cx);
            }
            Event::WindowGeomChange(_) => self.apply_responsive(cx),
            // hashchange (`#l=`, `#lang`) arrives as Signal on web.
            Event::Signal => {
                self.sync_lang(cx);
                self.paint_nav_login(cx);
            }
            // Widths are known after a draw, and script faces load after the
            // first one: measure the nav and fit the id lines again.
            Event::Draw(_) => {
                self.measure_top_bar(cx);
                self.fit_ids(cx);
            }
            Event::NextFrame(_) if self.redraw_next_frame => {
                self.redraw_next_frame = false;
                self.ui.redraw(cx);
            }
            _ => {}
        }
    }
}
