<script lang="ts">
	import Globe from '@lucide/svelte/icons/globe';
	import { app, scopes, widen } from './state.svelte';

	/** Plays here (the city or postal code), its whole country, or the world. */
	const options = $derived(scopes());
</script>

{#if app.location && options.length > 1}
	<div class="scopes" role="group" aria-label="How far to look">
		{#each options as option (option.id)}
			<button
				class:on={app.location.area.id === option.id}
				aria-pressed={app.location.area.id === option.id}
				onclick={() => widen(option)}
			>
				{#if option.kind === 'world'}<Globe size={14} strokeWidth={2.5} aria-hidden="true" />{/if}
				<span>{option.name}</span>
			</button>
		{/each}
	</div>
{/if}

<style>
	.scopes {
		display: flex;
		margin-top: 8px;
		padding: 3px;
		gap: 3px;
		border-radius: 10px;
		background: var(--bg);
	}

	.scopes button {
		flex: 1;
		min-width: 0;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		padding: 6px 8px;
		border-radius: 8px;
		font-size: var(--text-sm);
		color: var(--muted);
	}

	.scopes button span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.scopes button.on {
		background: var(--panel);
		color: var(--accent);
		font-weight: 700;
		box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
	}
</style>
