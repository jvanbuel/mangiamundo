<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { country } from './state.svelte';
	import type { Discover } from './types';

	let { discover, onselect }: { discover: Discover; onselect: (code: string) => void } = $props();

	const groups = $derived(
		discover.continents
			.filter((continent) => continent.available > 0)
			.map((continent) => ({
				continent,
				countries: discover.countries
					.filter((c) => c.continent === continent.code)
					.map((c) => ({ ...c, info: country(c.code) }))
					.sort((a, b) => (a.info?.name ?? '').localeCompare(b.info?.name ?? ''))
			}))
	);
</script>

{#each groups as group (group.continent.code)}
	<section>
		<h3>{group.continent.name}</h3>
		<ul>
			{#each group.countries as entry (entry.code)}
				<li>
					<button onclick={() => onselect(entry.code)}>
						<span class="flag" aria-hidden="true">{entry.info?.flag}</span>
						<span class="text">
							<span class="name">{entry.info?.name ?? entry.code}</span>
							<span class="muted">{entry.places} {entry.places === 1 ? 'place' : 'places'}</span>
						</span>
						{#if entry.visited > 0}
							<span class="tasted" title="Tasted"><Check size={14} strokeWidth={3} aria-label="Tasted" /></span>
						{/if}
					</button>
				</li>
			{/each}
		</ul>
	</section>
{/each}

<style>
	section + section {
		margin-top: 8px;
	}

	h3 {
		font-size: var(--text-base);
		margin-bottom: 8px;
	}

	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 8px;
	}

	button {
		width: 100%;
		height: 100%;
		min-height: 58px;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 10px;
		border-radius: 12px;
		background: var(--panel-raised);
		text-align: left;
	}

	button:hover {
		background: color-mix(in srgb, var(--accent) 12%, var(--panel-raised));
	}

	.flag {
		font-size: 26px;
		line-height: 1;
	}

	.text {
		flex: 1;
		min-width: 0;
		display: grid;
		line-height: 1.25;
	}

	.name {
		font-weight: 700;
		overflow-wrap: anywhere;
	}

	.text .muted {
		font-size: var(--text-sm);
	}

	.tasted {
		flex: none;
		display: grid;
		color: var(--discovered-text);
	}
</style>
