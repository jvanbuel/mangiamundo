import { describe as group, expect, it } from 'vitest';
import { byLevel, describe, nextRewards } from './rewards';
import type { LevelReward, Profile } from './types';

const reward = (level: number, kind: LevelReward['kind'], name: string, unlocked: boolean): LevelReward => ({
	id: name.toLowerCase().replace(/ /g, '-'),
	kind,
	name,
	description: '',
	level,
	unlocked
});

const rewards = [
	reward(1, 'title', 'Curious Nibbler', true),
	reward(1, 'theme', 'Classic', true),
	reward(2, 'theme', 'Night Market', false),
	reward(3, 'title', 'Street Food Seeker', false),
	reward(3, 'card', 'Postcard', false)
];

group('rewards', () => {
	it('groups by level, in order', () => {
		expect(byLevel(rewards).map((l) => [l.level, l.rewards.length])).toEqual([
			[1, 2],
			[2, 1],
			[3, 2]
		]);
	});

	it('names what the next level brings', () => {
		const next = nextRewards({ rewards: rewards.map((r) => ({ ...r, unlocked: r.level <= 2 })) } as Profile);
		expect(next?.level).toBe(3);
		expect(describe(next!.rewards)).toBe('Street Food Seeker title and Postcard share card');
		expect(nextRewards({ rewards: rewards.map((r) => ({ ...r, unlocked: true })) } as Profile)).toBeNull();
	});
});
