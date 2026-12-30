import type { Celebration } from './types';

const parse = (day: string) => new Date(`${day}T12:00:00Z`);

export const month = (day: string) => parse(day).toLocaleDateString(undefined, { month: 'short', timeZone: 'UTC' });
export const dayNumber = (day: string) => parse(day).getUTCDate();

/** When a celebration is, seen from today: "On now", "Tomorrow", "In 12 days". */
export function when(c: Pick<Celebration, 'starts' | 'ends' | 'approximate'>, today = new Date().toISOString().slice(0, 10)): string {
	const days = Math.round((parse(c.starts).getTime() - parse(today).getTime()) / 86_400_000);
	const text = days > 1 ? `In ${days} days` : days === 1 ? 'Tomorrow' : c.ends > today ? 'On now' : 'Today';
	return c.approximate ? `${text} (date may shift)` : text;
}
