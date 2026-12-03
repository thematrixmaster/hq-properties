import { goto } from '$app/navigation';
import { PUBLIC_SERVER_URL } from '$env/static/public';
import { session, stats } from './stores';
import type { InboxItem, InboxKind, Page, Post, Review, ReviewChanges, Stats } from './types';

export class ApiError extends Error {
	constructor(message: string, public status: number) {
		super(message);
	}
}

type Options = Omit<RequestInit, 'body'> & { json?: unknown; body?: BodyInit };

/** fetch wrapper: sends the session cookie, parses JSON, and redirects to /login on 401. */
export async function api<T = unknown>(path: string, opts: Options = {}): Promise<T> {
	const headers = new Headers(opts.headers);
	headers.set('Accept', 'application/json');

	let body = opts.body;
	if (opts.json !== undefined) {
		headers.set('Content-Type', 'application/json');
		body = JSON.stringify(opts.json);
	}

	let res: Response;
	try {
		res = await fetch(PUBLIC_SERVER_URL + path, {
			...opts,
			headers,
			body,
			credentials: 'include'
		});
	} catch (_e) {
		throw new ApiError('Cannot reach the server. Check your connection and try again.', 0);
	}

	if (res.status === 401 && !path.startsWith('/auth/')) {
		session.set('out');
		goto('/login');
		throw new ApiError('Your session has expired. Please log in again.', 401);
	}

	if (!res.ok) {
		let message = `${res.status} ${res.statusText}`;
		try {
			const data = await res.json();
			if (data?.details) message = data.details;
		} catch (_e) {
			/* not JSON */
		}
		throw new ApiError(message, res.status);
	}

	if (res.status === 204) return undefined as T;
	return (await res.json()) as T;
}

export const auth = {
	me: () => api<{ authenticated: boolean }>('/auth/me'),
	login: (password: string) =>
		api<{ authenticated: boolean }>('/auth/login', { method: 'POST', json: { password } }),
	logout: () => api('/auth/logout', { method: 'POST' })
};

export async function refreshStats() {
	stats.set(await api<Stats>('/admin/stats'));
}

export type ReviewStatus = 'pending' | 'published' | 'all';

export const reviews = {
	list: (status: ReviewStatus, limit: number, offset: number) =>
		api<Page<Review>>(`/admin/reviews?status=${status}&limit=${limit}&offset=${offset}`),
	update: (id: number, changes: ReviewChanges) =>
		api<Review>(`/admin/reviews/${id}`, { method: 'PUT', json: changes }),
	remove: (id: number) => api(`/reviews/${id}`, { method: 'DELETE' })
};

export const posts = {
	list: (limit: number, offset: number) =>
		api<Page<Post>>(`/posts?limit=${limit}&offset=${offset}`),
	create: (post: { img_url: string; title: string; body: string }) =>
		api<Post>('/posts', { method: 'POST', json: post }),
	remove: (id: number) => api(`/posts/${id}`, { method: 'DELETE' }),
	uploadImage: (file: File) => {
		const form = new FormData();
		form.append('file', file);
		return api<{ url: string }>('/admin/uploads', { method: 'POST', body: form });
	}
};

const inboxPaths: Record<InboxKind, string> = {
	contact: '/contact',
	buyer: '/buyers',
	seller: '/sellers'
};

export const inbox = {
	list: (kind: InboxKind | 'all', limit: number, offset: number) =>
		api<Page<InboxItem>>(`/admin/inbox?kind=${kind}&limit=${limit}&offset=${offset}`),
	remove: (item: InboxItem) =>
		api(`${inboxPaths[item.kind]}/${item.data.id}`, { method: 'DELETE' })
};
