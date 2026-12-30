<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { app, toggleVisit } from './state.svelte';
	import { visitedToday, type Place } from './types';

	let { place }: { place: Place } = $props();

	// Ticks so "Visited" turns back into "Check in again" after midnight.
	let now = $state(new Date());
	$effect(() => {
		const timer = setInterval(() => (now = new Date()), 60_000);
		return () => clearInterval(timer);
	});
	const today = $derived(visitedToday(place, now));

	function toggle() {
		now = new Date();
		// Past midnight the label just changed: let the user see it before acting.
		if (visitedToday(place, now) !== today) return;
		void toggleVisit(place);
	}
</script>

<button class="check" class:done={today} aria-pressed={today} disabled={app.busyPlace !== null} onclick={toggle}>
	{#if today}<Check size={16} strokeWidth={3} /> Visited{:else if place.visits.length}Check in again{:else}Check in{/if}
</button>

<style>
	.check {
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-height: 40px;
		padding: 0 14px;
		border-radius: 12px;
		border: 1px solid var(--line);
		background: var(--panel);
		color: var(--accent-text);
		font-size: var(--text-sm);
		font-weight: 700;
	}

	.check.done {
		border-color: transparent;
		background: color-mix(in srgb, var(--discovered) 20%, var(--panel));
		color: var(--discovered-text);
	}

	.check:disabled {
		opacity: 0.6;
	}
</style>
