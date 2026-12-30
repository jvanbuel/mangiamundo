<script lang="ts">
	import Dices from '@lucide/svelte/icons/dices';
	import { app, spin } from './state.svelte';
	import type { Discover } from './types';

	let { discover, place }: { discover: Discover; place: string } = $props();

	const tasted = $derived(discover.world.discovered);
	const kitchens = $derived(discover.world.available);
</script>

<section>
	<h2>{kitchens} {kitchens === 1 ? 'kitchen' : 'kitchens'} of the world in {place}</h2>
	<p class="muted">
		{#if tasted === 0}
			Pick a country and find out where its food is cooked.
		{:else if tasted < kitchens}
			You have tasted {tasted} so far. Where to next?
		{:else}
			You have tasted every one of them.
		{/if}
	</p>
	<button disabled={app.spinning} onclick={spin}>
		<Dices size={18} strokeWidth={2.5} aria-hidden="true" />{app.spinning ? 'Finding a place…' : 'Surprise me'}
	</button>
</section>

<style>
	h2 {
		font-size: var(--text-xl);
		line-height: 1.25;
	}

	p {
		margin: 4px 0 12px;
	}

	button {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		width: 100%;
		min-height: 46px;
		border-radius: 12px;
		background: var(--accent);
		color: var(--on-accent);
		font-weight: 700;
	}

	button:disabled {
		opacity: 0.8;
	}
</style>
