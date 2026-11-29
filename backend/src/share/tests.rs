use std::collections::HashMap;

use super::card::{card_svg, fit};
use super::*;
use crate::game::Status;

#[test]
fn card_renders_a_png_with_the_world_and_text() {
    let statuses = HashMap::from([
        ("PE", Status::Discovered),
        ("JP", Status::Completed),
        ("BE", Status::Available),
    ]);
    let svg = card_svg(
        &statuses,
        "2 of 3 countries tasted",
        "Brussels & co · Level 2",
        CardStyle::Classic,
    );
    assert!(
        svg.contains("fill=\"#e0a100\""),
        "tasted countries are gold"
    );
    assert!(svg.contains("Brussels &amp; co"), "text is escaped");
    let png = card_png(
        &statuses,
        "2 of 3 countries tasted",
        "Brussels · Level 2",
        CardStyle::Classic,
    )
    .unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert!(png.len() > 10_000, "a real picture, not a blank one");
}

#[test]
fn every_card_style_renders_and_keeps_the_medal_colours() {
    let statuses = HashMap::from([("PE", Status::Discovered), ("JP", Status::Completed)]);
    for id in ["classic", "postcard", "night-market", "gilded", "aurora"] {
        let style = CardStyle::from_id(id);
        assert!(
            id == "classic" || style != CardStyle::Classic,
            "{id} is known"
        );
        let svg = card_svg(&statuses, "2 of 3 countries tasted", "Brussels", style);
        assert!(
            svg.contains("fill=\"#e0a100\"") || svg.contains("fill=\"#f2c14e\""),
            "{id}: tasted countries are gold"
        );
        // Written to the target dir to look at; rendering must not fail.
        let png = card_png(&statuses, "2 of 3 countries tasted", "Brussels", style).unwrap();
        assert!(png.len() > 10_000, "{id}: a real picture");
        if let Ok(dir) = std::env::var("CARD_PREVIEW_DIR") {
            std::fs::write(format!("{dir}/card-{id}.png"), png).unwrap();
        }
    }
    assert_eq!(CardStyle::from_id("nonsense"), CardStyle::Classic);
}

#[test]
fn visit_headlines_name_the_food() {
    let visit = |countries: &[&str]| SharedVisit {
        place: "Casa".into(),
        countries: countries
            .iter()
            .map(std::string::ToString::to_string)
            .collect(),
        date: "2026-11-22".into(),
    };
    assert_eq!(visit_headline(&visit(&["PE"])), "Peruvian food at Casa");
    assert_eq!(visit_headline(&visit(&[])), "Dinner at Casa");
    assert_eq!(pretty_date("2026-11-02"), "2 Nov 2026");
    assert_eq!(fit("Short", 10), "Short");
    assert_eq!(fit("A very long restaurant name", 10), "A very lo…");
}
