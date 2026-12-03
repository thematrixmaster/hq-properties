<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { inbox, refreshStats } from '$lib/api';
	import { notify, notifyError, confirmAction } from '$lib/stores';
	import {
		formatDateTime,
		inboxFields,
		inboxMessage,
		inboxName,
		inboxSummary,
		kindLabel,
		timeAgo
	} from '$lib/format';
	import type { InboxItem, InboxKind } from '$lib/types';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import Icon from '$lib/components/Icon.svelte';

	const LIMIT = 20;
	const filters: { id: InboxKind | 'all'; label: string }[] = [
		{ id: 'all', label: 'All' },
		{ id: 'contact', label: 'Messages' },
		{ id: 'buyer', label: 'Buyers' },
		{ id: 'seller', label: 'Sellers' }
	];

	let kind: InboxKind | 'all' = 'all';
	let offset = 0;
	let items: InboxItem[] | undefined;
	let size = 0;
	let openKey: string | null = null;
	let busyKey: string | undefined;

	const keyOf = (item: InboxItem) => `${item.kind}-${item.data.id}`;

	async function load() {
		try {
			const res = await inbox.list(kind, LIMIT, offset);
			items = res.data;
			size = res.size;
			if (items.length === 0 && offset > 0) {
				offset = Math.max(0, offset - LIMIT);
				return load();
			}
		} catch (e) {
			notifyError(e);
		}
	}

	function selectFilter(id: InboxKind | 'all') {
		kind = id;
		offset = 0;
		items = undefined;
		load();
	}

	const toggle = (item: InboxItem) => (openKey = openKey === keyOf(item) ? null : keyOf(item));

	async function remove(item: InboxItem) {
		const ok = await confirmAction(
			'Delete this entry?',
			`The ${kindLabel[item.kind].toLowerCase()} from ${inboxName(item)} will be permanently deleted.`
		);
		if (!ok) return;
		busyKey = keyOf(item);
		try {
			await inbox.remove(item);
			notify('Deleted.');
			openKey = null;
			await Promise.all([load(), refreshStats()]);
		} catch (e) {
			notifyError(e);
		} finally {
			busyKey = undefined;
		}
	}

	onMount(() => {
		// Links from the dashboard open a specific entry: /inbox?open=contact-12
		openKey = $page.url.searchParams.get('open');
		load();
	});
</script>

<PageHeader
	title="Inbox"
	subtitle="Everyone who has contacted you through the website."
/>

<div class="tabs" role="tablist">
	{#each filters as f}
		<button
			role="tab"
			aria-selected={kind === f.id}
			class:active={kind === f.id}
			on:click={() => selectFilter(f.id)}
		>
			{f.label}
		</button>
	{/each}
</div>

{#if items === undefined}
	<p class="muted">Loading…</p>
{:else if items.length === 0}
	<div class="card empty">Nothing here yet.</div>
{:else}
	<ul class="card list">
		{#each items as item (keyOf(item))}
			{@const open = openKey === keyOf(item)}
			<li class:open aria-busy={busyKey === keyOf(item)}>
				<button class="row" aria-expanded={open} on:click={() => toggle(item)}>
					<span class={`pill ${item.kind}`}>{kindLabel[item.kind]}</span>
					<span class="name">{inboxName(item)}</span>
					<span class="summary muted">{inboxSummary(item)}</span>
					<span class="when muted" title={formatDateTime(item.data.created_at)}>
						{timeAgo(item.data.created_at)}
					</span>
					<span class="chevron"><Icon name="chevron" /></span>
				</button>

				{#if open}
					<div class="detail">
						<dl>
							{#each inboxFields(item) as [label, value]}
								<dt>{label}</dt>
								<dd>
									{#if label === 'Email'}
										<a href={`mailto:${value}`}>{value}</a>
									{:else if label === 'Phone'}
										<a href={`tel:${value}`}>{value}</a>
									{:else}
										{value}
									{/if}
								</dd>
							{/each}
							<dt>Received</dt>
							<dd>{formatDateTime(item.data.created_at)}</dd>
						</dl>

						{#if inboxMessage(item)}
							<blockquote>{inboxMessage(item)}</blockquote>
						{/if}

						<div class="actions">
							<button
								class="danger small"
								disabled={busyKey === keyOf(item)}
								on:click={() => remove(item)}
							>
								<Icon name="trash" /> Delete
							</button>
						</div>
					</div>
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<Pagination
	{size}
	limit={LIMIT}
	{offset}
	onPage={(o) => {
		offset = o;
		openKey = null;
		load();
	}}
/>

<style lang="scss">
	.tabs {
		margin-bottom: var(--gap-md);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li + li {
		border-top: 1px solid var(--color-line);
	}
	li.open {
		background: var(--color-glass);
	}
	li[aria-busy='true'] {
		opacity: 0.6;
	}
	.row {
		width: 100%;
		display: grid;
		/* Fixed pill column keeps every name on the same left edge; minmax(0, …)
		   lets the text tracks shrink instead of overflowing the row. */
		grid-template-columns: minmax(var(--pill-col), max-content) minmax(0, 1fr) minmax(0, 2fr) minmax(0, auto) auto;
		gap: var(--gap);
		align-items: center;
		padding: 0.9rem var(--gap-md);
		text-align: left;
		font-weight: 400;
		background: none;
		border: none;
		border-radius: 0;
		&:hover:not(:disabled) {
			box-shadow: none;
			background: var(--color-glass);
		}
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
	}
	.chevron {
		display: flex;
		flex: none;
		color: var(--color-text-muted);
		transition: transform 0.15s;
	}
	li.open .chevron {
		transform: rotate(180deg);
	}

	.detail {
		padding: 0.25rem var(--gap-md) var(--gap-md);
	}
	dl {
		display: grid;
		grid-template-columns: 9rem 1fr;
		gap: 0.45rem 1rem;
		margin: 0 0 1.25rem 0;
	}
	dt {
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 1px;
		text-transform: uppercase;
		color: var(--color-text-muted);
		padding-top: 0.1rem;
	}
	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
	blockquote {
		margin: 0 0 1.25rem 0;
		overflow-wrap: anywhere;
		padding: 1rem 1.25rem;
		white-space: pre-line;
		line-height: 1.55;
		border-left: 0.2rem solid var(--color-theme-1);
		background: rgba(0, 0, 0, 0.2);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		align-items: center;
		justify-content: flex-end;
	}

	/* Tablet: drop the summary, keep the row on one line. */
	@media (max-width: 900px) {
		.row {
			grid-template-columns: minmax(var(--pill-col), max-content) minmax(0, 1fr) minmax(0, auto) auto;
		}
		.summary {
			display: none;
		}
	}
	/* Phone: stack name/time over the kind pill so nothing is clipped. */
	@media (max-width: 560px) {
		.row {
			grid-template-columns: minmax(0, 1fr) auto;
			gap: 0.3rem var(--gap-sm);
			padding: 0.75rem var(--page-pad-x);
		}
		.chevron {
			display: none;
		}
		.name {
			grid-column: 1;
			grid-row: 1;
		}
		.when {
			grid-column: 2;
			grid-row: 1;
			justify-self: end;
		}
		.row :global(.pill) {
			grid-column: 1 / -1;
			grid-row: 2;
			justify-self: start;
		}
		.detail {
			padding: 0.25rem var(--page-pad-x) 1.25rem;
		}
		dl {
			grid-template-columns: 1fr;
			gap: 0.15rem;
			& dd {
				margin-bottom: 0.5rem;
			}
		}
		blockquote {
			padding: 0.85rem 1rem;
		}
		.actions {
			& :global(button),
			& :global(a) {
				flex: 1 1 auto;
			}
		}
	}
</style>
