import type { Profile, LevelReward } from '../types';
import { app, type Theme } from './app.svelte';

export const PROJECTION_KEY = 'mangiamundo.projection';
export const THEME_KEY = 'mangiamundo.theme';
export const PALETTE_KEY = 'mangiamundo.palette';
export const CARD_STYLE_KEY = 'mangiamundo.cardStyle';

export function setProjection(projection: 'globe' | 'mercator') {
	app.projection = projection;
	localStorage.setItem(PROJECTION_KEY, JSON.stringify(projection));
}

export function setTheme(theme: Theme) {
	// The attribute goes first so anything reacting to `app.theme` already sees the new colours.
	if (theme === 'system') delete document.documentElement.dataset.theme;
	else document.documentElement.dataset.theme = theme;
	localStorage.setItem(THEME_KEY, JSON.stringify(theme));
	app.theme = theme;
}

/** Whether `profile` unlocked the reward of `kind` with this id. Unknown profile: yes,
 * so a saved choice shows at once while progress loads. */
export function unlocked(profile: Profile | undefined, kind: LevelReward['kind'], id: string): boolean {
	if (id === 'classic') return true;
	return !profile || profile.rewards.some((r) => r.kind === kind && r.id === id && r.unlocked);
}

export function setPalette(palette: string) {
	try {
		localStorage.setItem(PALETTE_KEY, JSON.stringify(palette));
	} catch {
		// Storage blocked or full: the choice still holds until the page closes.
	}
	app.palette = palette;
}

export function setCardStyle(style: string) {
	try {
		localStorage.setItem(CARD_STYLE_KEY, JSON.stringify(style));
	} catch {
		// Storage blocked or full: the choice still holds until the page closes.
	}
	app.cardStyle = style;
}

/** The map theme to show: the chosen one while it is unlocked, classic otherwise (after
 * check-ins were removed, or on another account). */
export function shownPalette(): string {
	return unlocked(app.discover?.profile, 'theme', app.palette) ? app.palette : 'classic';
}

/** The card style to share with, by the same rule. */
export function shownCardStyle(): string {
	return unlocked(app.discover?.profile, 'card', app.cardStyle) ? app.cardStyle : 'classic';
}

/** Puts the map theme on the page, for the colours in `palettes.css`. */
export function applyPalette(palette: string) {
	if (palette === 'classic') delete document.documentElement.dataset.palette;
	else document.documentElement.dataset.palette = palette;
}
