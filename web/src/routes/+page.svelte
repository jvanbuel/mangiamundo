<script lang="ts">
	import { onMount } from 'svelte';
	import AddEntry from '#lib/AddEntry.svelte';
	import CityIntro from '#lib/CityIntro.svelte';
	import Badges from '#lib/Badges.svelte';
	import CountryDetail from '#lib/CountryDetail.svelte';
	import ComingUp from '#lib/ComingUp.svelte';
	import CountryList from '#lib/CountryList.svelte';
	import LocationPicker from '#lib/LocationPicker.svelte';
	import MapStage from '#lib/MapStage.svelte';
	import PanelHeader from '#lib/PanelHeader.svelte';
	import Passport from '#lib/Passport.svelte';
	import PlaceDetail from '#lib/PlaceDetail.svelte';
	import ProgressWheel from '#lib/ProgressWheel.svelte';
	import SettingsCard from '#lib/SettingsCard.svelte';
	import Toasts from '#lib/Toasts.svelte';
	import UnknownFood from '#lib/UnknownFood.svelte';
	import Welcome from '#lib/Welcome.svelte';
	import { app, applyPalette, country, init, refresh, select, shownPalette, toast } from '#lib/state.svelte.ts';
	let pickerOpen = $state(false);
	let settingsOpen = $state(false);
	let adding = $state(false);

	const selected = $derived(app.discover?.countries.find((c) => c.code === app.selected) ?? null);
	/** Open: a country's list, with its progress when the area has places of it. */
	const open = $derived(app.selected && app.discover ? app.selected : null);
	const place = $derived(app.location?.area.name ?? null);

	// A country or place opens at its top, and going back returns to where the list was. On a
	// phone the page scrolls; beside the map only the panel does.
	let panel = $state<HTMLElement>();
	const depth = $derived(app.placeId ? 2 : open ? 1 : 0);
	const view = $derived(app.placeId ?? open ?? '');
	const scroller = () => (matchMedia('(max-width: 760px)').matches ? document.scrollingElement : panel);
	const left = [0, 0, 0];
	let was = { view: '', depth: 0 };
	$effect.pre(() => {
		if (view !== was.view) left[was.depth] = scroller()?.scrollTop ?? 0;
	});
	$effect(() => {
		if (view === was.view) return;
		const top = depth < was.depth ? left[depth] : 0;
		was = { view, depth };
		scroller()?.scrollTo({ top });
	});

	let systemDark = $state(false);

	// The map theme goes on the page before the map reads its colours (in a later effect).
	const palette = $derived(shownPalette());
	$effect.pre(() => applyPalette(palette));

	onMount(() => {
		history.scrollRestoration = 'manual';
		init();
		const media = matchMedia('(prefers-color-scheme: dark)');
		const update = () => (systemDark = media.matches);
		update();
		media.addEventListener('change', update);
		return () => media.removeEventListener('change', update);
	});

	/** A country with no place in the area opens the nearest places elsewhere. */
	function pick(code: string, name: string) {
		if (!country(code)) {
			toast(null, `No ${name} food known`, `The game has no cuisine for ${name} yet.`);
			return;
		}
		app.tab = 'countries';
		select(code);
	}
</script>

{#if app.areaProgress}<ProgressWheel progress={app.areaProgress} />{/if}
<Toasts />

<main>
	<MapStage {systemDark} {palette} onselect={pick} />

	<aside bind:this={panel}>
		<PanelHeader bind:pickerOpen bind:settingsOpen />

		{#if settingsOpen}
			<SettingsCard />
		{/if}

		{#if pickerOpen && app.location}
			<div class="card"><LocationPicker onclose={() => (pickerOpen = false)} /></div>
		{/if}

		{#if !app.location}
			<Welcome />
		{:else if app.error}
			<div class="card">
				<p>{app.error}</p>
				<button class="retry" onclick={refresh}>Try again</button>
			</div>
		{:else if !app.discover}
			<p class="muted pad">Looking for kitchens in {place}…</p>
		{:else if app.discover.world.available === 0 && !open && !app.placeId}
			<!-- A country tapped on the map still opens, with its nearest places elsewhere. -->
			<div class="card">
				<h2>Nothing found here yet</h2>
				<p class="muted">
					No restaurants with a national cuisine turned up in {place}.
					{app.location.area.kind === 'postal_code' ? 'Try the whole city or' : 'Try'} another location.
				</p>
			</div>
			<AddEntry bind:adding />
		{:else}
			{#if app.placeId}
				<section><PlaceDetail place={app.detail} /></section>
			{:else if open}
				<section><CountryDetail code={open} progress={selected} onback={() => select(null)} /></section>
			{:else}
				<div class="tabs" role="tablist">
					<button role="tab" aria-selected={app.tab === 'countries'} onclick={() => (app.tab = 'countries')}>Discover</button>
					<button role="tab" aria-selected={app.tab === 'badges'} onclick={() => (app.tab = 'badges')}>Your journey</button>
				</div>
				{#if app.tab === 'countries'}
					<div class:dim={app.loading}><CityIntro discover={app.discover} place={place ?? ''} /></div>
					{#if app.celebrations.length}
						<div class="card"><ComingUp celebrations={app.celebrations} /></div>
					{/if}
					<CountryList discover={app.discover} onselect={select} />
					{#if !adding}<UnknownFood areaId={app.location.area.id} />{/if}
					<AddEntry bind:adding />
				{:else}
					<div class="card" class:dim={app.loading}><Passport discover={app.discover} areaId={app.location.area.id} /></div>
					<Badges badges={app.discover.badges} events={app.discover.events} quests={app.discover.quests} />
				{/if}
			{/if}
		{/if}

		<footer class="site-footer"><a href="/privacy/">Privacy</a> · <a href="mailto:hello@mangiamundo.com">Contact</a></footer>
	</aside>
</main>

<style>
	main {
		display: grid;
		grid-template-columns: 400px 1fr;
		height: 100dvh;
	}

	aside {
		grid-column: 1;
		grid-row: 1;
		overflow-y: auto;
		padding: 20px 16px 32px;
		background: var(--panel);
		border-right: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	/* Always at the bottom of the panel, however short its content. */
	.site-footer {
		margin-top: auto;
		padding-top: 8px;
		font-size: var(--text-xs);
		color: var(--muted);
	}

	.site-footer a {
		color: inherit;
	}

	/* Panels sit on a tinted surface. The heavy lower edge is kept for things you can press. */
	.card {
		padding: 16px;
		border-radius: 14px;
		background: var(--panel-raised);
		transition: opacity 0.2s;
	}

	.dim {
		opacity: 0.6;
	}

	.card h2 {
		font-size: var(--text-lg);
		margin-bottom: 6px;
	}

	.card p {
		margin: 0 0 12px;
	}

	.pad {
		padding: 0 4px;
	}

	.retry {
		padding: 8px 14px;
		border-radius: 10px;
		background: var(--accent);
		color: var(--on-accent);
		font-weight: 700;
	}

	.tabs {
		display: grid;
		grid-template-columns: 1fr 1fr;
		border-bottom: 1px solid var(--line);
	}

	.tabs button {
		padding: 10px;
		color: var(--muted);
		border-bottom: 2px solid transparent;
		margin-bottom: -1px;
		font-weight: 700;
	}

	.tabs button[aria-selected='true'] {
		color: var(--text);
		border-bottom-color: var(--accent);
	}

	/* On a phone the whole page scrolls, the map with it. */
	@media (max-width: 760px) {
		main {
			display: block;
			height: auto;
		}

		aside {
			position: relative;
			z-index: 2;
			min-height: calc(70svh + 16px);
			margin-top: -16px;
			padding: 12px 16px 28px;
			overflow: visible;
			border-right: 0;
			border-radius: 18px 18px 0 0;
			box-shadow: 0 -2px 12px var(--shadow);
		}
	}
</style>
