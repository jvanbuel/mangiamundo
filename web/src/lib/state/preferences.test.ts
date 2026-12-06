import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Discover } from '../types';

let app: typeof import('./app.svelte').app;
let prefs: typeof import('./preferences');

beforeEach(async () => {
	vi.resetModules();
	app = (await import('./app.svelte')).app;
	prefs = await import('./preferences');
	localStorage.clear();
});

const at = (unlocked: string[]) =>
	({
		profile: {
			rewards: ['night-market', 'atlas'].map((id) => ({
				id,
				kind: 'theme',
				name: id,
				description: '',
				level: 2,
				unlocked: unlocked.includes(id)
			}))
		}
	}) as unknown as Discover;

describe('map themes', () => {
	it('shows the chosen theme only while it is unlocked', () => {
		prefs.setPalette('atlas');
		expect(localStorage.getItem(prefs.PALETTE_KEY)).toBe('"atlas"');
		// Before progress loads, the saved choice shows at once.
		expect(prefs.shownPalette()).toBe('atlas');
		app.discover = at(['night-market', 'atlas']);
		expect(prefs.shownPalette()).toBe('atlas');
		// Check-ins removed, or another account: back to classic, the choice kept.
		app.discover = at(['night-market']);
		expect(prefs.shownPalette()).toBe('classic');
		expect(app.palette).toBe('atlas');
	});

	it('puts the theme on the page, classic as none', () => {
		prefs.applyPalette('aurora');
		expect(document.documentElement.dataset.palette).toBe('aurora');
		prefs.applyPalette('classic');
		expect(document.documentElement.dataset.palette).toBeUndefined();
	});
});
