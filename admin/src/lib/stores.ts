import { writable } from 'svelte/store';
import type { Stats } from './types';

export type Alert = {
	msg: string;
	mode: 'success' | 'danger';
	ms?: number;
};

/** Toast message, same API as the public site's alert store. */
export const alert = writable<Alert | undefined>();

export const notify = (msg: string) => alert.set({ msg, mode: 'success' });
export const notifyError = (err: unknown) =>
	alert.set({ msg: err instanceof Error ? err.message : String(err), mode: 'danger', ms: 6000 });

/** 'unknown' until the layout has asked the API whether we're logged in. */
export const session = writable<'unknown' | 'in' | 'out'>('unknown');

/** Dashboard counters; also drives the sidebar's pending badge. */
export const stats = writable<Stats | undefined>();

type ConfirmRequest = {
	title: string;
	message: string;
	confirmLabel: string;
	resolve: (ok: boolean) => void;
};

export const confirmRequest = writable<ConfirmRequest | undefined>();

/** Opens the confirm dialog; resolves true if the user confirms. */
export const confirmAction = (title: string, message: string, confirmLabel = 'Delete') =>
	new Promise<boolean>((resolve) => confirmRequest.set({ title, message, confirmLabel, resolve }));
