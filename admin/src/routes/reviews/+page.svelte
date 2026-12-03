<script lang="ts">
	import { onMount } from 'svelte';
	import { reviews, refreshStats } from '$lib/api';
	import type { ReviewStatus } from '$lib/api';
	import { stats, notify, notifyError, confirmAction } from '$lib/stores';
	import { formatDate, formatDateTime } from '$lib/format';
	import type { Review, ReviewChanges } from '$lib/types';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import ReviewPreview from './ReviewPreview.svelte';

	const LIMIT = 10;
	const tabs: { id: ReviewStatus; label: string }[] = [
		{ id: 'pending', label: 'Awaiting approval' },
		{ id: 'published', label: 'Published' },
		{ id: 'all', label: 'All' }
	];

	let status: ReviewStatus = 'pending';
	let offset = 0;
	let items: Review[] | undefined;
	let size = 0;
	let busyId: number | undefined;

	// Edit drawer state
	let editing: Review | undefined;
	let draft: ReviewChanges;
	let saving = false;

	async function load() {
		try {
			const page = await reviews.list(status, LIMIT, offset);
			items = page.data;
			size = page.size;
			// If the last item on a page was removed, step back a page.
			if (items.length === 0 && offset > 0) {
				offset = Math.max(0, offset - LIMIT);
				return load();
			}
		} catch (e) {
			notifyError(e);
		}
	}

	function selectTab(id: ReviewStatus) {
		status = id;
		offset = 0;
		items = undefined;
		load();
	}

	const changesOf = (r: Review): ReviewChanges => ({
		first_name: r.first_name,
		last_name: r.last_name,
		body: r.body,
		anonymous: r.anonymous,
		published: r.published
	});

	async function save(review: Review, changes: ReviewChanges, message: string) {
		busyId = review.id;
		try {
			await reviews.update(review.id, changes);
			notify(message);
			await Promise.all([load(), refreshStats()]);
			return true;
		} catch (e) {
			notifyError(e);
			return false;
		} finally {
			busyId = undefined;
		}
	}

	const approve = (r: Review) =>
		save(r, { ...changesOf(r), published: true }, 'Testimonial approved. It is now on the website.');

	const unpublish = (r: Review) =>
		save(r, { ...changesOf(r), published: false }, 'Testimonial hidden from the website.');

	async function remove(r: Review) {
		const ok = await confirmAction(
			'Delete testimonial?',
			`This permanently deletes the testimonial from ${r.first_name} ${r.last_name}. This cannot be undone.`
		);
		if (!ok) return;
		busyId = r.id;
		try {
			await reviews.remove(r.id);
			notify('Testimonial deleted.');
			await Promise.all([load(), refreshStats()]);
		} catch (e) {
			notifyError(e);
		} finally {
			busyId = undefined;
		}
	}

	function openEditor(r: Review) {
		editing = r;
		draft = changesOf(r);
	}

	async function saveEdit(publish?: boolean) {
		if (!editing) return;
		saving = true;
		const changes = { ...draft, published: publish ?? draft.published };
		const msg = publish && !editing.published ? 'Saved and approved.' : 'Changes saved.';
		if (await save(editing, changes, msg)) editing = undefined;
		saving = false;
	}

	$: draftValid = !!draft?.first_name.trim() && !!draft?.body.trim();

	onMount(load);
</script>

<PageHeader
	title="Testimonials"
	subtitle="New testimonials stay hidden until you approve them. You can fix typos before publishing."
/>

<div class="tabs" role="tablist">
	{#each tabs as tab}
		<button
			role="tab"
			aria-selected={status === tab.id}
			class:active={status === tab.id}
			on:click={() => selectTab(tab.id)}
		>
			{tab.label}
			{#if tab.id === 'pending' && $stats?.pending_reviews}
				<span class="count">{$stats.pending_reviews}</span>
			{/if}
		</button>
	{/each}
</div>

<div class="list">
	{#if items === undefined}
		<p class="muted">Loading…</p>
	{:else if items.length === 0}
		<div class="card empty">
			{status === 'pending'
				? 'Nothing to review. New testimonials will show up here.'
				: 'No testimonials yet.'}
		</div>
	{:else}
		{#each items as r (r.id)}
			<article class="card" class:pending={!r.published} aria-busy={busyId === r.id}>
				<header>
					<div class="who">
						<h2>{r.first_name} {r.last_name}</h2>
						{#if r.anonymous}
							<span class="muted note">Shown as "Anonymous" on the website</span>
						{/if}
					</div>
					<div class="meta">
						<span class="muted" title={formatDateTime(r.created_at)}>{formatDate(r.created_at)}</span>
						<span class={`pill ${r.published ? 'published' : 'pending'}`}>
							{r.published ? 'Published' : 'Pending'}
						</span>
					</div>
				</header>

				<p class="body">{r.body}</p>

				<footer>
					<button class="danger small" disabled={busyId === r.id} on:click={() => remove(r)}>
						<Icon name="trash" /> Delete
					</button>
					<span class="spacer" />
					<button class="secondary small" disabled={busyId === r.id} on:click={() => openEditor(r)}>
						<Icon name="edit" /> Edit
					</button>
					{#if r.published}
						<button class="secondary small" disabled={busyId === r.id} on:click={() => unpublish(r)}>
							<Icon name="eyeOff" /> Unpublish
						</button>
					{:else}
						<button class="success small" disabled={busyId === r.id} on:click={() => approve(r)}>
							<Icon name="check" /> Approve
						</button>
					{/if}
				</footer>
			</article>
		{/each}
	{/if}
</div>

<Pagination
	{size}
	limit={LIMIT}
	{offset}
	onPage={(o) => {
		offset = o;
		load();
	}}
/>

<Drawer open={!!editing} title="Edit testimonial" on:close={() => (editing = undefined)}>
	{#if editing}
		<form id="edit-review" on:submit|preventDefault={() => saveEdit()}>
			<div class="row">
				<div class="field">
					<label for="first_name">First name</label>
					<input id="first_name" type="text" bind:value={draft.first_name} required />
				</div>
				<div class="field">
					<label for="last_name">Last name</label>
					<input id="last_name" type="text" bind:value={draft.last_name} />
				</div>
			</div>

			<div class="field">
				<label for="body">Testimonial</label>
				<textarea id="body" rows="9" bind:value={draft.body} required />
			</div>

			<label class="checkbox">
				<input type="checkbox" bind:checked={draft.anonymous} />
				Show as "Anonymous" (hide the client's name)
			</label>
		</form>

		<div class="preview">
			<span class="label">Preview on the website</span>
			<ReviewPreview review={{ ...editing, ...draft }} />
		</div>
	{/if}

	<svelte:fragment slot="footer">
		<button class="secondary" on:click={() => (editing = undefined)}>Cancel</button>
		<button type="submit" form="edit-review" class="secondary" disabled={saving || !draftValid}>
			Save
		</button>
		{#if editing && !editing.published}
			<button class="success" disabled={saving || !draftValid} on:click={() => saveEdit(true)}>
				<Icon name="check" /> Save &amp; approve
			</button>
		{/if}
	</svelte:fragment>
</Drawer>

<style lang="scss">
	.tabs {
		margin-bottom: 1.5rem;
	}
	.list {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}
	article {
		border-left: 0.25rem solid #3ddc75;
		&.pending {
			border-left-color: var(--color-pending);
		}
		&[aria-busy='true'] {
			opacity: 0.6;
		}
	}
	header {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem 1rem;
		justify-content: space-between;
		align-items: baseline;
		margin-bottom: 0.75rem;
	}
	.who {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 0.75rem;
		align-items: baseline;
	}
	.note {
		font-size: 0.85rem;
	}
	.meta {
		display: flex;
		gap: 0.75rem;
		align-items: center;
		font-size: 0.9rem;
	}
	.body {
		white-space: pre-line;
		margin-bottom: 1rem;
	}
	footer {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		align-items: center;
	}
	.spacer {
		flex: 1;
	}

	.row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1.25rem;
	}
	/* The drawer is full width on a phone, where two name columns are too tight. */
	@media (max-width: 560px) {
		.row {
			grid-template-columns: 1fr;
			gap: 0;
		}
	}
	.checkbox {
		margin-bottom: 2rem;
	}
	.preview .label {
		display: block;
		margin-bottom: 0.6rem;
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 1px;
		text-transform: uppercase;
		color: var(--color-text-muted);
	}
</style>
