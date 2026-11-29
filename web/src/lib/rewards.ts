import type { Profile, LevelReward } from './types';

/** Three colours to preview a map theme or card style by: sea, land, and a lit country. */
export const SWATCHES: Record<LevelReward['kind'], Record<string, [string, string, string]>> = {
	title: {},
	theme: {
		classic: ['#dbe5ef', '#fbfaf7', '#2873c2'],
		'night-market': ['#1a0f2e', '#2e2148', '#e0409a'],
		'spice-route': ['#ecdcc2', '#fffaf2', '#c4512f'],
		atlas: ['#cddbd2', '#f8f0dc', '#3a7d6e'],
		aurora: ['#0d1b29', '#1b2d40', '#7c5cff']
	},
	card: {
		classic: ['#dbe5ef', '#ffffff', '#2873c2'],
		postcard: ['#d6e4de', '#fbf4e4', '#b5462f'],
		'night-market': ['#1a0f2e', '#140a24', '#e0409a'],
		gilded: ['#1f2a38', '#16202c', '#e0a100'],
		aurora: ['#1d0f3a', '#2ee6a8', '#7c5cff']
	}
};

/** Rewards grouped by the level that unlocks them, in level order. */
export function byLevel(rewards: LevelReward[]): { level: number; rewards: LevelReward[] }[] {
	const levels = new Map<number, LevelReward[]>();
	for (const r of rewards) levels.set(r.level, [...(levels.get(r.level) ?? []), r]);
	return [...levels].map(([level, rewards]) => ({ level, rewards }));
}

/** The next level that unlocks something, and what; null past the last one. */
export function nextRewards(profile: Profile): { level: number; rewards: LevelReward[] } | null {
	return byLevel(profile.rewards.filter((r) => !r.unlocked))[0] ?? null;
}

const KIND: Record<LevelReward['kind'], string> = { title: 'title', theme: 'map theme', card: 'share card' };

/** "Flavour Voyager title and Night Market share card". */
export function describe(rewards: LevelReward[]): string {
	const parts = rewards.map((r) => `${r.name} ${KIND[r.kind]}`);
	return parts.length > 1 ? `${parts.slice(0, -1).join(', ')} and ${parts.at(-1)}` : (parts[0] ?? '');
}

export const kindLabel = (kind: LevelReward['kind']) => KIND[kind];
