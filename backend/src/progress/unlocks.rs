//! What a check-in unlocked: the difference between a player's progress before and after.

use serde::Serialize;
use utoipa::ToSchema;

use super::Progress;
use crate::catalog;
use crate::game::{self, BadgeKind, LevelReward, LevelRewardKind, Status};

/// What a check-in unlocked, announced to the player.
#[derive(Debug, Serialize, PartialEq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UnlockedKind {
    /// A country reached gold, platinum or diamond.
    Country,
    Badge,
    /// The badge of a time-limited event.
    Event,
    Level,
}

/// One thing a check-in unlocked, with the words to announce it.
#[derive(Debug, Serialize, PartialEq, ToSchema)]
pub struct Unlocked {
    pub kind: UnlockedKind,
    /// For `country`: its code, to show its flag.
    #[schema(required = true)]
    pub country: Option<String>,
    /// For `badge`: which medal to show.
    #[schema(required = true)]
    pub badge: Option<BadgeKind>,
    /// For `level`: the level reached.
    #[schema(required = true)]
    pub level: Option<u32>,
    pub title: String,
    pub text: String,
}

impl Unlocked {
    fn new(kind: UnlockedKind, title: String, text: String) -> Self {
        Unlocked {
            kind,
            country: None,
            badge: None,
            level: None,
            title,
            text,
        }
    }
}

/// Everything that is in `after` and wasn't in `before`: countries that reached a new
/// status, badges, event badges and a new level, in that order. `area` is the area's name.
pub fn unlocked(before: &Progress, after: &Progress, area: &str) -> Vec<Unlocked> {
    let mut out = Vec::new();
    for now in &after.summary.countries {
        let was = before.summary.countries.iter().find(|c| c.code == now.code);
        let was = was.map_or(Status::Available, |c| c.status);
        if now.status <= was {
            continue;
        }
        let Some(country) = catalog::country(&now.code) else {
            continue;
        };
        let more = format!("{} more for diamond.", now.goal.saturating_sub(now.visited));
        let (medal, text) = match now.status {
            Status::Available => continue,
            Status::Discovered => ("gold", more),
            Status::Platinum => ("platinum", more),
            Status::Completed => (
                "diamond",
                format!("You visited {} of its places in {area}.", now.visited),
            ),
        };
        out.push(Unlocked {
            country: Some(now.code.clone()),
            ..Unlocked::new(
                UnlockedKind::Country,
                format!("{}: {medal}", country.name),
                text,
            )
        });
    }
    for badge in after.summary.badges.iter().filter(|b| b.earned) {
        let had = before.summary.badges.iter();
        if !had.filter(|b| b.earned).any(|b| b.id == badge.id) {
            out.push(Unlocked {
                badge: Some(badge.kind),
                ..Unlocked::new(
                    UnlockedKind::Badge,
                    format!("Badge earned: {}", badge.title),
                    badge.description.clone(),
                )
            });
        }
    }
    for event in after.events.iter().filter(|e| e.earned) {
        let had = before.events.iter();
        if !had
            .filter(|e| e.earned)
            .any(|e| e.event.id == event.event.id)
        {
            out.push(Unlocked::new(
                UnlockedKind::Event,
                format!("Badge earned: {}", event.event.title),
                "Earned while it lasted.".into(),
            ));
        }
    }
    let profile = &after.summary.profile;
    let was = before.summary.profile.level;
    if profile.level > was {
        out.push(Unlocked {
            level: Some(profile.level),
            ..Unlocked::new(
                UnlockedKind::Level,
                format!("Level {}: {}", profile.level, profile.title),
                level_text(&game::unlocked_between(was, profile.level), profile.xp),
            )
        });
    }
    out
}

/// What a new level brought: its title, a map theme, a card style. Just the XP when it
/// brought nothing new, past the last level with rewards.
fn level_text(rewards: &[LevelReward], xp: u32) -> String {
    let unlocked: Vec<String> = rewards
        .iter()
        .filter_map(|r| match r.kind {
            LevelRewardKind::Title => None,
            LevelRewardKind::Theme => Some(format!("the {} map theme", r.name)),
            LevelRewardKind::Card => Some(format!("the {} share card", r.name)),
        })
        .collect();
    match unlocked.as_slice() {
        [] if rewards.is_empty() => format!("{xp} XP so far."),
        [] => "A new title to go by.".to_string(),
        [one] => format!("Unlocked {one}."),
        [first @ .., last] => format!("Unlocked {} and {last}.", first.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::level_text;
    use crate::game::unlocked_between;

    #[test]
    fn a_new_level_says_what_it_unlocked() {
        assert_eq!(
            level_text(&unlocked_between(1, 2), 120),
            "Unlocked the Night Market map theme."
        );
        assert_eq!(
            level_text(&unlocked_between(2, 5), 1700),
            "Unlocked the Postcard share card, the Spice Route map theme and the Night Market share card."
        );
        assert_eq!(
            level_text(&unlocked_between(6, 7), 3600),
            "A new title to go by."
        );
        assert_eq!(
            level_text(&unlocked_between(20, 21), 40_000),
            "40000 XP so far."
        );
    }
}
