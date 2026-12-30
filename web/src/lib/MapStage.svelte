<script lang="ts">
	import WorldMap from './WorldMap.svelte';
	import Globe from '@lucide/svelte/icons/globe';
	import MapIcon from '@lucide/svelte/icons/map';
	import { app, setProjection } from './state.svelte';

	let { systemDark, palette, onselect }: {
		/** Whether the system is in dark mode, so the map repaints when it changes. */
		systemDark: boolean;
		/** The map theme shown, for the same reason. */
		palette: string;
		onselect: (code: string, name: string, available: boolean) => void;
	} = $props();

	const globe = $derived(app.projection === 'globe');
	/** The map shows what you have tasted; how often is for "Your journey". */
	const progress = $derived(
		(app.discover?.countries ?? []).map((c) => (c.status === 'available' ? c : { ...c, status: 'discovered' as const }))
	);
	const legend = $derived(
		[
			{ status: 'available', label: 'To discover' },
			{ status: 'discovered', label: 'Tasted' }
		].filter((l) => progress.some((c) => c.status === l.status))
	);
</script>

<div class="stage">
	{#if app.catalog}
		<WorldMap
			countries={app.catalog.countries}
			{progress}
			selected={app.selected}
			location={app.location}
			projection={app.projection}
			theme={`${app.theme}-${systemDark}-${palette}`}
			spinning={app.spinning}
			{onselect}
		/>
	{/if}

	<div class="controls">
		<button
			aria-label={globe ? 'Show a flat map' : 'Show a globe'}
			title={globe ? 'Show a flat map' : 'Show a globe'}
			onclick={() => setProjection(globe ? 'mercator' : 'globe')}
		>
			{#if globe}<MapIcon size={20} aria-hidden="true" />{:else}<Globe size={20} aria-hidden="true" />{/if}
		</button>
	</div>

	{#if legend.length}<ul class="legend" aria-label="Legend">
		{#each legend as l (l.status)}<li><span class="swatch {l.status}"></span>{l.label}</li>{/each}
	</ul>{/if}
</div>

<style>
	.stage {
		position: relative;
		grid-column: 2;
		grid-row: 1;
		min-height: 0;
		overflow: hidden;
	}

	.controls {
		position: absolute;
		top: 16px;
		right: 16px;
		z-index: 1;
	}

	.controls button {
		display: grid;
		place-items: center;
		width: 44px;
		height: 44px;
		border-radius: 50%;
		background: var(--glass);
		border: 1px solid var(--line);
		color: var(--muted);
	}

	.legend {
		position: absolute;
		left: 16px;
		bottom: 16px;
		z-index: 1;
		list-style: none;
		margin: 0;
		padding: 8px 12px;
		display: flex;
		flex-wrap: wrap;
		gap: 4px 14px;
		border-radius: 10px;
		background: var(--glass);
		border: 1px solid var(--line);
		font-size: var(--text-xs);
		color: var(--muted);
	}

	.legend li {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	/* The same shapes as the list's status marks, so the states don't rest on colour alone. */
	.swatch {
		width: 12px;
		height: 12px;
		border-radius: 50%;
		border: 2px solid var(--available-edge);
		background: var(--available);
	}

	.swatch.discovered {
		border-color: var(--discovered);
		background: linear-gradient(to top, var(--discovered) 50%, transparent 50%);
	}

	@media (max-width: 760px) {
		.stage {
			height: 30svh;
			min-height: 190px;
		}

		/* The panel's rounded top lies over the last 16px of the map. */
		.legend {
			left: 8px;
			bottom: 24px;
			padding: 4px 10px;
		}

		.stage :global(.map) {
			bottom: 16px;
		}

		.controls {
			top: 8px;
			right: 8px;
		}
	}
</style>
