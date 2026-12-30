import { expect, it } from 'vitest';
import { when } from './celebrations';

const on = (starts: string, ends = starts, approximate = false) => when({ starts, ends, approximate }, '2026-12-30');

it('says when a celebration is, seen from today', () => {
	expect(on('2027-01-11')).toBe('In 12 days');
	expect(on('2026-12-31')).toBe('Tomorrow');
	expect(on('2026-12-30')).toBe('Today');
	expect(on('2026-12-29', '2027-01-01')).toBe('On now');
	expect(on('2027-01-11', '2027-01-11', true)).toBe('In 12 days (date may shift)');
});
