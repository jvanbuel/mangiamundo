<script lang="ts">
	import LocationPicker from './LocationPicker.svelte';
</script>

<div class="card welcome">
	<h2>Which of the world's kitchens are near you?</h2>
	<p class="muted">
		People from all over the world cook in your city. Tell us where you are and discover whose food you can
		eat nearby, and what they are celebrating.
	</p>
	<LocationPicker />
	<p class="muted about">
		No account needed: the places you visit are kept for this device. Signing in with Google, Apple or
		email is optional and only keeps them on all your devices. <a href="/privacy/">Privacy policy</a>
	</p>
</div>

<style>
	.card .about {
		margin: 14px 0 0;
		font-size: var(--text-xs);
	}

	/* Panels sit on a tinted surface. The heavy lower edge is kept for things you can press. */
	.card {
		padding: 16px;
		border-radius: 14px;
		background: var(--panel-raised);
		transition: opacity 0.2s;
	}

	.card h2 {
		font-size: var(--text-lg);
		margin-bottom: 6px;
	}

	.card p {
		margin: 0 0 12px;
	}

	.welcome h2 {
		font-size: var(--text-xl);
		line-height: 1.25;
	}
</style>
