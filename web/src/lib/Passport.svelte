<script lang="ts">
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import Gift from '@lucide/svelte/icons/gift';
	import { shareProgress } from './api';
	import { describe, nextRewards } from './rewards';
	import Rewards from './Rewards.svelte';
	import { app, setCardStyle, shownCardStyle } from './state.svelte';
	import ShareButton from './ShareButton.svelte';
	import type { Discover } from './types';

	let { discover, areaId }: { discover: Discover; areaId: string } = $props();

	const profile = $derived(discover.profile);
	const next = $derived(nextRewards(profile));
	const unlockedCount = $derived(profile.rewards.filter((r) => r.unlocked).length);
	const cards = $derived(profile.rewards.filter((r) => r.kind === 'card' && r.unlocked));
	const pct = (part: number, whole: number) => (whole ? (part / whole) * 100 : 0);

	let showRewards = $state(false);
</script>

{#snippet rewards()}
	<div class="rewards">
		<button class="rewards-toggle" aria-expanded={showRewards} onclick={() => (showRewards = !showRewards)}>
			<Gift size={16} strokeWidth={2.5} aria-hidden="true" />
			<span class="next">
				{#if next}
					<strong>Level {next.level}</strong> unlocks the {describe(next.rewards)}
				{:else}
					Every reward unlocked. Well eaten!
				{/if}
			</span>
			<span class="count muted">{unlockedCount}/{profile.rewards.length}</span>
			<ChevronDown size={16} strokeWidth={2.5} aria-hidden="true" class="chevron" />
		</button>
		{#if showRewards}<Rewards {profile} />{/if}
	</div>
{/snippet}

<section class="passport">
	{#if discover.places_visited === 0}
		<!-- All zeros say nothing yet: one line on how to start instead. -->
		<div class="start">
			<strong>Level {profile.level} · {profile.title}</strong>
			<p class="muted">Check in at a restaurant to taste the first of your {discover.world.available} countries. Levels unlock titles, map themes and share cards.</p>
		</div>
		{@render rewards()}
	{:else}
	<div class="stat">
		<div class="row">
			<span>Level {profile.level} <span class="title">{profile.title}</span></span>
			<span class="muted">{profile.xp} / {profile.next_level_xp} XP</span>
		</div>
		<div class="bar">
			<span style:width="{pct(profile.xp - profile.level_xp, profile.next_level_xp - profile.level_xp)}%"></span>
		</div>
	</div>
	{@render rewards()}

	<div class="stat">
		<div class="row">
			<span>Countries tasted</span>
			<span><strong>{discover.world.discovered}</strong> <span class="muted">of {discover.world.available}</span></span>
		</div>
		<div class="bar"><span style:width="{pct(discover.world.discovered, discover.world.available)}%"></span></div>
	</div>

	<dl class="totals">
		<div><dt>Places visited</dt><dd>{discover.places_visited} <span class="muted">of {discover.places}</span></dd></div>
		<div><dt>Diamond countries</dt><dd>{discover.world.completed}</dd></div>
		<div>
			<dt>Month streak</dt>
			<dd>{profile.streak} <span class="muted">{profile.streak === 1 ? 'month' : 'months'} · best {profile.best_streak}</span></dd>
		</div>
	</dl>

	<div class="share">
		<ShareButton
			label="Share my map"
			link={async () => {
				const link = await shareProgress(areaId, shownCardStyle());
				app.publicLink++;
				return link;
			}}
		/>
		{#if cards.length > 1}
			<label class="card-style">
				<span class="muted">Card</span>
				<select value={shownCardStyle()} onchange={(e) => setCardStyle(e.currentTarget.value)}>
					{#each cards as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
				</select>
			</label>
		{/if}
		<span class="muted">Makes a public link to your map, level and badges.</span>
	</div>
	{/if}
</section>

<style>
	.passport {
		display: grid;
		gap: 14px;
	}

	.start p {
		margin: 2px 0 0;
	}

	.stat {
		display: grid;
		gap: 6px;
	}

	.row {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: 8px;
		font-weight: 700;
	}

	.row .muted {
		font-weight: 500;
	}

	.totals {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
		margin: 0;
		padding-top: 12px;
		border-top: 1px solid var(--line);
	}

	dt {
		color: var(--muted);
		font-size: var(--text-sm);
	}

	dd {
		margin: 2px 0 0;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.title {
		color: var(--discovered-text);
		margin-left: 4px;
	}

	.rewards {
		display: grid;
		gap: 12px;
		padding: 10px 12px;
		border-radius: 12px;
		background: var(--panel);
		border: 1px solid var(--line);
	}

	.rewards-toggle {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		text-align: left;
		font-size: var(--text-sm);
		color: var(--text);
	}

	.rewards-toggle > :global(svg:first-child) {
		flex: none;
		color: var(--discovered-text);
	}

	.next {
		flex: 1;
		min-width: 0;
	}

	.count {
		font-size: var(--text-xs);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.rewards-toggle :global(.chevron) {
		flex: none;
		color: var(--muted);
		transition: transform 0.15s;
	}

	.rewards-toggle[aria-expanded='true'] :global(.chevron) {
		transform: rotate(180deg);
	}

	.card-style {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.card-style select {
		font: inherit;
		font-weight: 700;
		color: var(--text);
		background: var(--panel);
		border: 1px solid var(--line);
		border-radius: 8px;
		padding: 3px 6px;
	}

	.share {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 6px 10px;
		font-size: var(--text-xs);
	}

	dd .muted {
		font-weight: 500;
	}
</style>
