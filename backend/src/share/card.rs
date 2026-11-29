//! The card image: a flat world map coloured by the player's progress, with a caption.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::hash::BuildHasher;
use std::sync::{Arc, OnceLock};

use resvg::{tiny_skia, usvg};
use serde::Deserialize;

use super::escape;
use crate::game::Status;

const W: f64 = 1200.0;
const H: f64 = 630.0;
/// The caption strip under the map.
const STRIP: f64 = 150.0;
/// The flat map's top edge; at 1200 px for 360° its 480 px reach down to 60° south, so
/// Antarctica and the far north (mostly ice) stay out.
const NORTH: f64 = 84.0;

#[derive(Deserialize)]
struct WorldCountry {
    code: String,
    /// Each ring is a flat list: lng, lat, lng, lat, ... Rings crossing the antimeridian
    /// run past ±180 instead of jumping.
    rings: Vec<Vec<f64>>,
}

/// The country outlines the apps draw too.
fn world() -> &'static [WorldCountry] {
    static WORLD: OnceLock<Vec<WorldCountry>> = OnceLock::new();
    WORLD.get_or_init(|| {
        serde_json::from_str(include_str!("../../../shared/world.json"))
            .expect("world.json is valid")
    })
}

fn fonts() -> Arc<usvg::fontdb::Database> {
    static FONTS: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_font_data(
                include_bytes!("../../../shared/fonts/res/font/nunito_extrabold.ttf").to_vec(),
            );
            db.load_font_data(
                include_bytes!("../../../shared/fonts/res/font/nunito_semibold.ttf").to_vec(),
            );
            Arc::new(db)
        })
        .clone()
}

/// A card's look: one of the card styles levels unlock (`game::rewards`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardStyle {
    Classic,
    Postcard,
    NightMarket,
    Gilded,
    Aurora,
}

/// A card style's colours: a (fill, border) pair per status, and the caption strip's.
struct Palette {
    ocean: &'static str,
    land: (&'static str, &'static str),
    available: (&'static str, &'static str),
    discovered: (&'static str, &'static str),
    platinum: (&'static str, &'static str),
    completed: (&'static str, &'static str),
    strip: &'static str,
    headline: &'static str,
    caption: &'static str,
}

/// The medal colours on a light card and on a dark one: they mean the same in every style.
const LIGHT_MEDALS: [(&str, &str); 3] = [
    ("#e0a100", "#8a6200"),
    ("#c3c8d0", "#5f6773"),
    ("#e3f5fe", "#2f8fc4"),
];
const DARK_MEDALS: [(&str, &str); 3] = [
    ("#f2c14e", "#f2c14e"),
    ("#c9ced6", "#eef1f5"),
    ("#e3f5fe", "#8fd6ff"),
];

impl CardStyle {
    /// The style with this id; classic for one this server doesn't know.
    pub fn from_id(id: &str) -> Self {
        match id {
            "postcard" => CardStyle::Postcard,
            "night-market" => CardStyle::NightMarket,
            "gilded" => CardStyle::Gilded,
            "aurora" => CardStyle::Aurora,
            _ => CardStyle::Classic,
        }
    }

    /// The public page's background and text colours, to match the card.
    pub fn page_colors(self) -> (&'static str, &'static str, &'static str) {
        match self {
            CardStyle::Classic => ("#f2f5f8", "#14263a", "#5a6a7d"),
            CardStyle::Postcard => ("#f3ead8", "#3a2e1f", "#7a6a52"),
            CardStyle::NightMarket => ("#100820", "#fbeaff", "#c4a8d8"),
            CardStyle::Gilded => ("#0f1722", "#f7e7b4", "#d9c48a"),
            CardStyle::Aurora => ("#071320", "#e9f7f2", "#8fd8c4"),
        }
    }

    fn palette(self) -> Palette {
        let medals = |[d, p, c]: [(&'static str, &'static str); 3]| (d, p, c);
        let (light_d, light_p, light_c) = medals(LIGHT_MEDALS);
        let (dark_d, dark_p, dark_c) = medals(DARK_MEDALS);
        match self {
            CardStyle::Classic => Palette {
                ocean: "#dbe5ef",
                land: ("#fbfaf7", "#cfd8e2"),
                available: ("#2873c2", "#1d5a9e"),
                discovered: light_d,
                platinum: light_p,
                completed: light_c,
                strip: "#ffffff",
                headline: "#14263a",
                caption: "#5a6a7d",
            },
            CardStyle::Postcard => Palette {
                ocean: "#d6e4de",
                land: ("#fbf4e4", "#c9b994"),
                available: ("#3d7f73", "#2b5d54"),
                discovered: light_d,
                platinum: light_p,
                completed: light_c,
                strip: "#fbf4e4",
                headline: "#3a2e1f",
                caption: "#7a6a52",
            },
            CardStyle::NightMarket => Palette {
                ocean: "#1a0f2e",
                land: ("#2e2148", "#140a24"),
                available: ("#e0409a", "#ff8cc8"),
                discovered: dark_d,
                platinum: dark_p,
                completed: dark_c,
                strip: "#140a24",
                headline: "#fbeaff",
                caption: "#c4a8d8",
            },
            CardStyle::Gilded => Palette {
                ocean: "#1f2a38",
                land: ("#2d3b4d", "#16202c"),
                available: ("#3b8fd9", "#8cc3f5"),
                discovered: dark_d,
                platinum: dark_p,
                completed: dark_c,
                strip: "#16202c",
                headline: "#f2c14e",
                caption: "#d9c48a",
            },
            CardStyle::Aurora => Palette {
                ocean: "url(#sky)",
                land: ("#1c2c40", "#0b1626"),
                available: ("#7c5cff", "#b9a8ff"),
                discovered: dark_d,
                platinum: dark_p,
                completed: dark_c,
                strip: "#0b1626",
                headline: "#e9f7f2",
                caption: "#8fd8c4",
            },
        }
    }

    /// Drawn under the countries: gradients and the aurora's bands.
    fn backdrop(self, map_h: f64) -> String {
        match self {
            CardStyle::Aurora => format!(
                r##"<defs>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1d0f3a"/><stop offset="1" stop-color="#06202c"/></linearGradient>
<filter id="glow" x="-20%" y="-50%" width="140%" height="200%"><feGaussianBlur stdDeviation="28"/></filter>
</defs>
<rect width="{W}" height="{map_h}" fill="url(#sky)"/>
<g filter="url(#glow)" opacity="0.55">
<path d="M-50 150 C 200 40, 420 230, 640 110 S 1050 30, 1260 140 L 1260 210 C 1000 120, 820 300, 600 190 S 180 160, -50 240 Z" fill="#2ee6a8"/>
<path d="M-50 60 C 260 0, 480 120, 760 40 S 1100 90, 1260 20 L 1260 80 C 1040 150, 820 90, 640 140 S 160 70, -50 120 Z" fill="#9b6bff"/>
</g>
"##
            ),
            _ => String::new(),
        }
    }

    /// Drawn over everything: frames, the stamp.
    fn overlay(self, map_h: f64) -> String {
        match self {
            CardStyle::Postcard => format!(
                r##"<rect x="14" y="14" width="{}" height="{}" rx="10" fill="none" stroke="#b5462f" stroke-width="5" stroke-dasharray="26 14"/>
<g transform="translate({} 34)">
<rect width="118" height="138" fill="#fbf4e4" stroke="#b5462f" stroke-width="3" stroke-dasharray="6 5"/>
<rect x="12" y="12" width="94" height="88" fill="#3d7f73"/>
<circle cx="59" cy="56" r="26" fill="#e0a100"/>
<text x="59" y="124" text-anchor="middle" font-family="Nunito" font-weight="800" font-size="12.5" fill="#b5462f">MANGIAMUNDO</text>
</g>
<g fill="none" stroke="#3a2e1f" stroke-opacity="0.55" stroke-width="3">
<circle cx="{}" cy="150" r="52"/>
<path d="M{} 132 q 30 -14 60 0 t 60 0 t 60 0 M{} 150 q 30 -14 60 0 t 60 0 t 60 0 M{} 168 q 30 -14 60 0 t 60 0 t 60 0"/>
</g>
"##,
                W - 28.0,
                H - 28.0,
                W - 162.0,
                W - 270.0,
                W - 450.0,
                W - 450.0,
                W - 450.0,
            ),
            CardStyle::Gilded => format!(
                r##"<defs><linearGradient id="gold" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe7a1"/><stop offset="0.35" stop-color="#e0a100"/><stop offset="0.6" stop-color="#fff2c2"/><stop offset="1" stop-color="#a87a00"/></linearGradient></defs>
<rect x="9" y="9" width="{}" height="{}" rx="6" fill="none" stroke="url(#gold)" stroke-width="18"/>
<rect x="28" y="28" width="{}" height="{}" rx="2" fill="none" stroke="#f2c14e" stroke-opacity="0.7" stroke-width="2"/>
<line x1="28" y1="{map_h}" x2="{}" y2="{map_h}" stroke="url(#gold)" stroke-width="4"/>
"##,
                W - 18.0,
                H - 18.0,
                W - 56.0,
                H - 56.0,
                W - 28.0,
            ),
            _ => String::new(),
        }
    }
}

/// Cuts text that wouldn't fit on the card's line, at about `max` characters.
pub(super) fn fit(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The card as SVG: a flat world map coloured by status in `style`'s colours, and the caption.
pub(super) fn card_svg<S: BuildHasher>(
    statuses: &HashMap<&str, Status, S>,
    headline: &str,
    caption: &str,
    style: CardStyle,
) -> String {
    let palette = style.palette();
    let map_h = H - STRIP;
    let scale = W / 360.0;
    let top = NORTH;
    // Countries without places nearby go in `land`; the others by their status.
    let mut paths: HashMap<Option<Status>, String> = HashMap::new();
    for country in world() {
        let status = statuses.get(country.code.as_str()).copied();
        let path = paths.entry(status).or_default();
        for ring in &country.rings {
            let lngs = ring.iter().step_by(2);
            let (min, max) = lngs.fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            // A ring that runs past the antimeridian is drawn again on the other side.
            let mut shifts = vec![0.0];
            if min < -180.0 {
                shifts.push(360.0);
            }
            if max > 180.0 {
                shifts.push(-360.0);
            }
            for shift in shifts {
                for (i, [lng, lat]) in ring.as_chunks::<2>().0.iter().enumerate() {
                    let x = (lng + shift + 180.0) * scale;
                    let y = (top - lat) * scale;
                    let _ = write!(path, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, x, y);
                }
                path.push('Z');
            }
        }
    }
    let fill = |status: Option<Status>| match status {
        None => (palette.land.0, palette.land.1, 0.6),
        Some(Status::Available) => (palette.available.0, palette.available.1, 0.8),
        Some(Status::Discovered) => (palette.discovered.0, palette.discovered.1, 0.8),
        Some(Status::Platinum) => (palette.platinum.0, palette.platinum.1, 0.8),
        Some(Status::Completed) => (palette.completed.0, palette.completed.1, 1.5),
    };
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">
<rect width="{W}" height="{map_h}" fill="{}"/>
{}<g clip-path="url(#map)" fill-rule="evenodd" stroke-linejoin="round">
<clipPath id="map"><rect width="{W}" height="{map_h}"/></clipPath>
"#,
        palette.ocean,
        style.backdrop(map_h),
    );
    // Land first, so lit countries' borders draw on top.
    for status in [
        None,
        Some(Status::Available),
        Some(Status::Discovered),
        Some(Status::Platinum),
        Some(Status::Completed),
    ] {
        if let Some(d) = paths.get(&status) {
            let (fill, stroke, width) = fill(status);
            let _ = writeln!(
                svg,
                r#"<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>"#
            );
        }
    }
    let _ = write!(
        svg,
        r#"</g>
<rect y="{map_h}" width="{W}" height="{STRIP}" fill="{}"/>
<text x="48" y="{}" font-family="Nunito" font-weight="800" font-size="52" fill="{}">{}</text>
<text x="48" y="{}" font-family="Nunito" font-weight="600" font-size="30" fill="{}">{}</text>
{}</svg>"#,
        palette.strip,
        map_h + 70.0,
        palette.headline,
        // About 36 of Nunito's widest-looking characters fit at 52 px, 60 at 30 px.
        escape(&fit(headline, 36)),
        map_h + 116.0,
        palette.caption,
        escape(&fit(caption, 60)),
        style.overlay(map_h),
    );
    svg
}

/// The card as PNG, 1200 × 630 like link previews.
pub fn card_png<S: BuildHasher>(
    statuses: &HashMap<&str, Status, S>,
    headline: &str,
    caption: &str,
    style: CardStyle,
) -> anyhow::Result<Vec<u8>> {
    let options = usvg::Options {
        fontdb: fonts(),
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(&card_svg(statuses, headline, caption, style), &options)?;
    let mut pixmap = tiny_skia::Pixmap::new(1200, 630).expect("the card has a size");
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap.encode_png()?)
}
