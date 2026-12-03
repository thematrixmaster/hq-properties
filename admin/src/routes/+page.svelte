<script lang="ts">
	import { onMount } from 'svelte';
	import { inbox, refreshStats } from '$lib/api';
	import { stats, notifyError } from '$lib/stores';
	import { inboxName, inboxSummary, kindLabel, timeAgo } from '$lib/format';
	import type { InboxItem } from '$lib/types';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import Icon from '$lib/components/Icon.svelte';

	let recent: InboxItem[] | undefined;

	onMount(async () => {
		try {
			const [_, page] = await Promise.all([refreshStats(), inbox.list('all', 5, 0)]);
			recent = page.data;
		} catch (e) {
			notifyError(e);
		}
	});

	const greeting = () => {
		const h = new Date().getHours();
		return h < 12 ? 'Good morning' : h < 18 ? 'Good afternoon' : 'Good evening';
	};
</script>

<PageHeader title="Dashboard" subtitle={`${greeting()}. Here's what's happening on hqproperties.ca.`} />

<section class="stats">
	<a href="/reviews" class="card stat" class:attention={$stats?.pending_reviews}>
		<span class="label"><Icon name="reviews" /> Awaiting approval</span>
		<span class="value">{$stats?.pending_reviews ?? '–'}</span>
		<span class="hint">
			{$stats?.pending_reviews ? 'Review testimonials →' : 'All testimonials reviewed'}
		</span>
	</a>
	<a href="/inbox" class="card stat">
		<span class="label"><Icon name="inbox" /> New messages</span>
		<span class="value">{$stats?.inbox_last_7_days ?? '–'}</span>
		<span class="hint">in the last 7 days · {$stats?.inbox_total ?? '–'} total</span>
	</a>
	<a href="/reviews" class="card stat">
		<span class="label"><Icon name="check" /> Published testimonials</span>
		<span class="value">{$stats?.published_reviews ?? '–'}</span>
		<span class="hint">shown on the website</span>
	</a>
	<a href="/posts" class="card stat">
		<span class="label"><Icon name="posts" /> Posts</span>
		<span class="value">{$stats?.posts ?? '–'}</span>
		<span class="hint">Add a new post →</span>
	</a>
</section>

<section class="recent">
	<div class="section-title">
		<h2>Latest messages</h2>
		<a href="/inbox">View inbox</a>
	</div>

	{#if recent === undefined}
		<p class="muted">Loading…</p>
	{:else if recent.length === 0}
		<div class="card empty">No messages yet.</div>
	{:else}
		<ul class="card flush">
			{#each recent as item (item.kind + item.data.id)}
				<li>
					<a href={`/inbox?open=${item.kind}-${item.data.id}`}>
						<span class={`pill ${item.kind}`}>{kindLabel[item.kind]}</span>
						<span class="name">{inboxName(item)}</span>
						<span class="summary muted">{inboxSummary(item)}</span>
						<span class="when muted">{timeAgo(item.data.created_at)}</span>
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style lang="scss">
	.stats {
		display: grid;
		/* 4 across on a laptop, 2 on a tablet, 1 on a phone, with no orphan tile. */
		grid-template-columns: repeat(auto-fit, minmax(10.5rem, 1fr));
		gap: var(--gap);
		margin-bottom: var(--gap-lg);
	}
	.stat {
		display: flex;
		flex-direction: column;
		min-width: 0;
		gap: 0.4rem;
		text-decoration: none;
		transition: border-color 0.15s;
		&:hover {
			color: inherit;
			border-color: var(--color-text);
		}
		&.attention {
			border-color: var(--color-pending);
			& .value {
				color: var(--color-pending);
			}
		}
	}
	.label {
		display: flex;
		align-items: center;
		min-width: 0;
		gap: 0.5rem;
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 1px;
		text-transform: uppercase;
		color: var(--color-text-muted);
	}
	.value {
		font-size: clamp(2rem, 1.4rem + 2vw, 2.6rem);
		font-weight: 800;
		line-height: 1.1;
	}
	.hint {
		font-size: 0.9rem;
		color: var(--color-text-muted);
		min-width: 0;
	}

	.section-title {
		display: flex;
		flex-wrap: wrap;
		gap: 0.3rem 1rem;
		justify-content: space-between;
		align-items: baseline;
		margin-bottom: var(--gap);
		& h2 {
			min-width: 0;
		}
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li + li {
		border-top: 1px solid var(--color-line);
	}
	li a {
		width: 100%;
		display: grid;
		/* Fixed pill column keeps every name on the same left edge. minmax(0, …)
		   is what lets the text tracks shrink: a plain `1fr` or a rem minimum
		   makes the row overflow instead of ellipsing. */
		grid-template-columns: minmax(var(--pill-col), max-content) minmax(0, 1fr) minmax(0, 2fr) minmax(0, auto);
		gap: var(--gap);
		align-items: center;
		padding: 0.8rem var(--gap-md);
		text-decoration: none;
		&:hover .name {
			color: var(--color-theme-1);
		}
		/* Belt and braces: no child may force the row wider than the card. */
		& > :global(*) {
			min-width: 0;
		}
	}
	.name {
		font-weight: 700;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.summary {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.when {
		font-size: 0.85rem;
		white-space: nowrap;
		justify-self: end;
	}
	/* Tablet: the one-line summary is the first thing to go. */
	@media (max-width: 900px) {
		li a {
			grid-template-columns: minmax(var(--pill-col), max-content) minmax(0, 1fr) minmax(0, auto);
		}
		.summary {
			display: none;
		}
	}
	/* Phone: name and time on top, kind underneath, nothing clipped. */
	@media (max-width: 560px) {
		li a {
			grid-template-columns: minmax(0, 1fr) auto;
			gap: 0.3rem var(--gap-sm);
			padding: 0.75rem var(--gap-md);
		}
		.name {
			grid-column: 1;
			grid-row: 1;
		}
		.when {
			grid-column: 2;
			grid-row: 1;
		}
		li a :global(.pill) {
			grid-column: 1 / -1;
			grid-row: 2;
			justify-self: start;
		}
	}
</style>
