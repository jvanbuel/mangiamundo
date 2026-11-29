use super::*;
use crate::game::rewards::{rewards, title};

#[test]
fn every_level_up_to_the_last_reward_unlocks_something() {
    for level in 2..=MAX_REWARD_LEVEL {
        assert!(
            !unlocked_between(level - 1, level).is_empty(),
            "level {level} unlocks nothing"
        );
    }
    assert_eq!(unlocked_between(MAX_REWARD_LEVEL, MAX_REWARD_LEVEL + 5), []);
    let last = rewards(1).iter().map(|r| r.level).max();
    assert_eq!(last, Some(MAX_REWARD_LEVEL));
}

#[test]
fn level_one_has_a_title_a_theme_and_a_card() {
    let unlocked: Vec<_> = rewards(1).into_iter().filter(|r| r.unlocked).collect();
    let kinds: Vec<_> = unlocked.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            LevelRewardKind::Title,
            LevelRewardKind::Theme,
            LevelRewardKind::Card
        ]
    );
    assert!(unlocked.iter().all(|r| r.level == 1));
}

#[test]
fn the_title_is_the_highest_one_reached() {
    assert_eq!(title(1), "Curious Nibbler");
    assert_eq!(title(4), "Spice Hunter");
    // Level 6 gives no title, so level 5's stays.
    assert_eq!(title(6), "Flavour Voyager");
    assert_eq!(title(40), "World Palate");
}

#[test]
fn rewards_are_checked_by_kind_and_level() {
    assert!(has_reward(LevelRewardKind::Card, "classic", 1));
    assert!(!has_reward(LevelRewardKind::Card, "postcard", 2));
    assert!(has_reward(LevelRewardKind::Card, "postcard", 3));
    // Aurora is a theme at 9 and a card only at 10.
    assert!(has_reward(LevelRewardKind::Theme, "aurora", 9));
    assert!(!has_reward(LevelRewardKind::Card, "aurora", 9));
    assert!(is_card("gilded") && !is_card("atlas"));
}

#[test]
fn ids_are_unique_within_a_kind() {
    let all = rewards(1);
    for (i, a) in all.iter().enumerate() {
        assert!(
            !all[i + 1..]
                .iter()
                .any(|b| a.kind == b.kind && a.id == b.id),
            "{} twice",
            a.id
        );
    }
}

#[test]
fn the_profile_carries_its_title_and_rewards() {
    let p = profile(Lifetime {
        visits: 10,
        countries: 6,
        ..Default::default()
    });
    assert_eq!(p.level, 3);
    assert_eq!(p.title, "Street Food Seeker");
    let card = p.rewards.iter().find(|r| r.id == "postcard").unwrap();
    assert!(card.unlocked);
    assert!(
        !p.rewards
            .iter()
            .find(|r| r.id == "spice-route")
            .unwrap()
            .unlocked
    );
}
