//! What levels unlock: a title to go by, map themes and share-card styles.
//!
//! Every level up to [`MAX_REWARD_LEVEL`] unlocks at least one. All of it is cosmetic, so
//! a new player misses no part of the game, and nothing is ever taken back by the server:
//! a level only goes down when check-ins are removed, and then the rewards follow it.

use serde::Serialize;

/// What a reward is.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LevelRewardKind {
    /// A name to go by, shown with the level.
    Title,
    /// Colours for the map and panels; clients choose among the unlocked ones.
    Theme,
    /// A look for the shared card image and public page.
    Card,
}

/// One thing a level unlocks.
#[derive(Debug, Serialize, PartialEq, utoipa::ToSchema)]
pub struct LevelReward {
    /// Stable within its kind: clients store a theme's id, and send a card style's id
    /// when sharing.
    pub id: String,
    pub kind: LevelRewardKind,
    pub name: String,
    pub description: String,
    /// The level that unlocks it.
    pub level: u32,
    pub unlocked: bool,
}

struct Def {
    id: &'static str,
    kind: LevelRewardKind,
    name: &'static str,
    description: &'static str,
    level: u32,
}

const fn def(
    level: u32,
    kind: LevelRewardKind,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> Def {
    Def {
        id,
        kind,
        name,
        description,
        level,
    }
}

use LevelRewardKind::{Card, Theme, Title};

/// In level order. The level-1 theme and card are the defaults everyone has.
const REWARDS: &[Def] = &[
    def(
        1,
        Title,
        "nibbler",
        "Curious Nibbler",
        "Everyone starts somewhere.",
    ),
    def(
        1,
        Theme,
        "classic",
        "Classic",
        "Blue seas, the way the map came.",
    ),
    def(
        1,
        Card,
        "classic",
        "Classic",
        "The map on a clean white card.",
    ),
    def(
        2,
        Title,
        "snack-scout",
        "Snack Scout",
        "You know where the good snacks are.",
    ),
    def(
        2,
        Theme,
        "night-market",
        "Night Market",
        "Neon pinks over a dark sea of stalls.",
    ),
    def(
        3,
        Title,
        "street-food-seeker",
        "Street Food Seeker",
        "Following the smell of the grill.",
    ),
    def(
        3,
        Card,
        "postcard",
        "Postcard",
        "Your map on a stamped postcard.",
    ),
    def(
        4,
        Title,
        "spice-hunter",
        "Spice Hunter",
        "Nothing is too hot.",
    ),
    def(
        4,
        Theme,
        "spice-route",
        "Spice Route",
        "Paprika, cinnamon and warm sand.",
    ),
    def(
        5,
        Title,
        "flavour-voyager",
        "Flavour Voyager",
        "Your palate has a passport.",
    ),
    def(
        5,
        Card,
        "night-market",
        "Night Market",
        "Your map glowing on a dark card.",
    ),
    def(
        6,
        Theme,
        "atlas",
        "Atlas",
        "An old explorer's chart, ink on paper.",
    ),
    def(
        7,
        Title,
        "globetrotting-gourmand",
        "Globetrotting Gourmand",
        "Seconds, in every country.",
    ),
    def(
        8,
        Card,
        "gilded",
        "Gilded",
        "A gold frame for a map worth showing off.",
    ),
    def(
        9,
        Title,
        "culinary-cartographer",
        "Culinary Cartographer",
        "You map the world by its food.",
    ),
    def(
        9,
        Theme,
        "aurora",
        "Aurora",
        "Violet lights over a polar night.",
    ),
    def(
        10,
        Card,
        "aurora",
        "Aurora",
        "Northern lights behind your map.",
    ),
    def(
        11,
        Title,
        "grand-taster",
        "Grand Taster",
        "Kitchens send you their new dishes first.",
    ),
    def(
        12,
        Title,
        "world-palate",
        "World Palate",
        "The world's kitchens know your name.",
    ),
];

/// The highest level that unlocks something.
pub const MAX_REWARD_LEVEL: u32 = 12;

/// Every reward, with whether `level` has unlocked it, in level order.
pub fn rewards(level: u32) -> Vec<LevelReward> {
    REWARDS
        .iter()
        .map(|d| LevelReward {
            id: d.id.to_string(),
            kind: d.kind,
            name: d.name.to_string(),
            description: d.description.to_string(),
            level: d.level,
            unlocked: d.level <= level,
        })
        .collect()
}

/// The title of the highest level reached that gives one.
pub fn title(level: u32) -> &'static str {
    REWARDS
        .iter()
        .rev()
        .find(|d| d.kind == Title && d.level <= level)
        .map_or("Curious Nibbler", |d| d.name)
}

/// What going from level `before` to `after` unlocked, in level order.
pub fn unlocked_between(before: u32, after: u32) -> Vec<LevelReward> {
    rewards(after)
        .into_iter()
        .filter(|r| r.level > before && r.level <= after)
        .collect()
}

/// Whether `id` is a reward of `kind` that `level` has unlocked.
pub fn has(kind: LevelRewardKind, id: &str, level: u32) -> bool {
    REWARDS
        .iter()
        .any(|d| d.kind == kind && d.id == id && d.level <= level)
}

/// Whether `id` is a card style at all, unlocked or not.
pub fn is_card(id: &str) -> bool {
    REWARDS.iter().any(|d| d.kind == Card && d.id == id)
}
