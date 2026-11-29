<script lang="ts">
	import Crown from '@lucide/svelte/icons/crown';
	import Image from '@lucide/svelte/icons/image';
	import Lock from '@lucide/svelte/icons/lock';
	import Palette from '@lucide/svelte/icons/palette';
	import { byLevel, kindLabel, SWATCHES } from './rewards';
	import { setCardStyle, setPalette, shownCardStyle, shownPalette } from './state.svelte';
	import type { Profile, LevelReward } from './types';

	let { profile }: { profile: Profile } = $props();

	const levels = $derived(byLevel(profile.rewards));
	const icons = { title: Crown, theme: Palette, card: Image };

	const inUse = (r: LevelReward) =>
		r.kind === 'theme' ? shownPalette() === r.id
		: r.kind === 'card' ? shownCardStyle() === r.id
		: r.name === profile.title;

	function use(r: LevelReward) {
		if (r.kind === 'theme') setPalette(r.id);
		else if (r.kind === 'card') setCardStyle(r.id);
	}
</script>

<ol class="ladder">
	{#each levels as { level, rewards } (level)}
		<li class:reached={level <= profile.level}>
			<span class="level" aria-label="Level {level}">{level}</span>
			<ul>
				{#each rewards as r (`${r.kind}-${r.id}`)}
					{@const Icon = icons[r.kind]}
					{@const swatch = SWATCHES[r.kind][r.id]}
					<li class="reward" class:locked={!r.unlocked}>
						{#if swatch}
							<span class="swatch" aria-hidden="true" style:--a={swatch[0]} style:--b={swatch[1]} style:--c={swatch[2]}></span>
						{:else}
							<span class="icon" aria-hidden="true"><Icon size={16} strokeWidth={2.5} /></span>
						{/if}
						<div class="info">
							<strong>{r.name}</strong>
							<span class="muted">{kindLabel(r.kind)} · {r.description}</span>
						</div>
						{#if !r.unlocked}
							<Lock size={16} strokeWidth={2.5} aria-label="Unlocks at level {r.level}" class="lock" />
						{:else if r.kind !== 'title'}
							<button class="use" aria-label="Use the {r.name} {kindLabel(r.kind)}" aria-pressed={inUse(r)} onclick={() => use(r)}>
								{inUse(r) ? 'In use' : 'Use'}
							</button>
						{:else if inUse(r)}
							<span class="current">Yours</span>
						{/if}
					</li>
				{/each}
			</ul>
		</li>
	{/each}
</ol>

<style>
	.ladder,
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}

	.ladder {
		display: grid;
		gap: 10px;
	}

	.ladder > li {
		display: grid;
		grid-template-columns: 28px 1fr;
		gap: 10px;
		align-items: start;
	}

	.level {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: 50%;
		font-size: var(--text-xs);
		font-weight: 800;
		color: var(--muted);
		background: var(--track);
		box-shadow: inset 0 0 0 1px var(--line);
		font-variant-numeric: tabular-nums;
	}

	.reached .level {
		color: var(--on-accent);
		background: var(--accent);
		box-shadow: none;
	}

	ul {
		display: grid;
		gap: 6px;
	}

	.reward {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 28px;
	}

	.reward.locked .info,
	.reward.locked .swatch,
	.reward.locked .icon {
		opacity: 0.55;
	}

	.info {
		display: grid;
		flex: 1;
		min-width: 0;
		line-height: 1.3;
	}

	.info .muted {
		font-size: var(--text-xs);
	}

	.icon {
		display: grid;
		place-items: center;
		width: 24px;
		height: 24px;
		flex: none;
		color: var(--discovered-text);
	}

	/* Sea on the left, land, and a lit country as a dot. */
	.swatch {
		width: 24px;
		height: 24px;
		flex: none;
		border-radius: 7px;
		background:
			radial-gradient(circle at 68% 62%, var(--c) 0 5px, transparent 5.5px),
			linear-gradient(135deg, var(--a) 0 48%, var(--b) 48% 100%);
		box-shadow: inset 0 0 0 1px var(--line);
	}

	.reward :global(.lock) {
		flex: none;
		color: var(--muted);
	}

	.use {
		flex: none;
		padding: 4px 12px;
		border-radius: 999px;
		font-size: var(--text-xs);
		font-weight: 800;
		color: var(--accent-text);
		background: var(--panel);
		border: 1px solid var(--line);
	}

	.use[aria-pressed='true'] {
		color: var(--on-accent);
		background: var(--accent);
		border-color: var(--accent);
	}

	.current {
		flex: none;
		font-size: var(--text-xs);
		font-weight: 800;
		color: var(--discovered-text);
	}
</style>
