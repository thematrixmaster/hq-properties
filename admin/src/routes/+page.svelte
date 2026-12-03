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
		<ul class="card">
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
		grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr));
		gap: 1rem;
		margin-bottom: 2.5rem;
	}
	.stat {
		display: flex;
		flex-direction: column;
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
		gap: 0.5rem;
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 1px;
		text-transform: uppercase;
		color: var(--color-text-muted);
	}
	.value {
		font-size: 2.6rem;
		font-weight: 800;
		line-height: 1.1;
	}
	.hint {
		font-size: 0.9rem;
		color: var(--color-text-muted);
	}

	.section-title {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		margin-bottom: 1rem;
		& h2 {
			text-transform: uppercase;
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
		display: grid;
		grid-template-columns: 7.5rem 11rem 1fr auto;
		gap: 1rem;
		align-items: center;
		padding: 0.8rem 0;
		text-decoration: none;
		&:hover .name {
			color: var(--color-theme-1);
		}
	}
	.name {
		font-weight: 700;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.summary {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.when {
		font-size: 0.85rem;
		white-space: nowrap;
	}
	@media (max-width: 700px) {
		li a {
			grid-template-columns: auto 1fr auto;
		}
		.summary {
			display: none;
		}
	}
</style>
