<script lang="ts">
	import { onMount } from 'svelte';
	import { posts, refreshStats } from '$lib/api';
	import { notify, notifyError, confirmAction } from '$lib/stores';
	import { formatDate } from '$lib/format';
	import type { Post } from '$lib/types';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import Icon from '$lib/components/Icon.svelte';

	const LIMIT = 12;
	const MAX_BYTES = 10 * 1024 * 1024;
	const ACCEPTED = ['image/jpeg', 'image/png', 'image/webp'];

	let items: Post[] | undefined;
	let size = 0;
	let offset = 0;
	let busyId: number | undefined;

	// New post drawer
	let creating = false;
	let title = '';
	let body = '';
	let imgUrl = '';
	let uploading = false;
	let publishing = false;
	let dragOver = false;
	let fileInput: HTMLInputElement;

	async function load() {
		try {
			const page = await posts.list(LIMIT, offset);
			items = page.data;
			size = page.size;
			if (items.length === 0 && offset > 0) {
				offset = Math.max(0, offset - LIMIT);
				return load();
			}
		} catch (e) {
			notifyError(e);
		}
	}

	function openCreator() {
		title = '';
		body = '';
		imgUrl = '';
		creating = true;
	}

	async function upload(file: File | undefined) {
		if (!file) return;
		if (!ACCEPTED.includes(file.type)) {
			notifyError('Please choose a JPEG, PNG or WebP image.');
			return;
		}
		if (file.size > MAX_BYTES) {
			notifyError('That image is larger than 10 MB. Please resize it and try again.');
			return;
		}
		uploading = true;
		try {
			imgUrl = (await posts.uploadImage(file)).url;
		} catch (e) {
			notifyError(e);
		} finally {
			uploading = false;
			if (fileInput) fileInput.value = '';
		}
	}

	function onDrop(e: DragEvent) {
		dragOver = false;
		upload(e.dataTransfer?.files?.[0]);
	}

	async function publish() {
		publishing = true;
		try {
			await posts.create({ img_url: imgUrl, title: title.trim(), body: body.trim() });
			notify('Post published.');
			creating = false;
			offset = 0;
			await Promise.all([load(), refreshStats()]);
		} catch (e) {
			notifyError(e);
		} finally {
			publishing = false;
		}
	}

	async function remove(p: Post) {
		const ok = await confirmAction(
			'Delete post?',
			`"${p.title}" will be removed from the website. This cannot be undone.`
		);
		if (!ok) return;
		busyId = p.id;
		try {
			await posts.remove(p.id);
			notify('Post deleted.');
			await Promise.all([load(), refreshStats()]);
		} catch (e) {
			notifyError(e);
		} finally {
			busyId = undefined;
		}
	}

	$: canPublish = !!imgUrl && !!title.trim() && !!body.trim() && !uploading && !publishing;

	onMount(load);
</script>

<PageHeader title="Posts" subtitle="Photos and news shown in the Media section of the website.">
	<button on:click={openCreator}><Icon name="plus" /> New post</button>
</PageHeader>

{#if items === undefined}
	<p class="muted">Loading…</p>
{:else if items.length === 0}
	<div class="card empty">No posts yet. Click "New post" to add one.</div>
{:else}
	<div class="grid">
		{#each items as p (p.id)}
			<article class="card post" aria-busy={busyId === p.id}>
				<div class="thumb"><img src={p.img_url} alt={p.title} loading="lazy" /></div>
				<div class="text">
					<h2>{p.title}</h2>
					<span class="muted date">{formatDate(p.created_at)}</span>
					<p>{p.body}</p>
				</div>
				<footer>
					<button class="danger small" disabled={busyId === p.id} on:click={() => remove(p)}>
						<Icon name="trash" /> Delete
					</button>
				</footer>
			</article>
		{/each}
	</div>
{/if}

<Pagination
	{size}
	limit={LIMIT}
	{offset}
	onPage={(o) => {
		offset = o;
		load();
	}}
/>

<Drawer open={creating} title="New post" on:close={() => (creating = false)}>
	<form id="new-post" on:submit|preventDefault={publish}>
		<div class="field">
			<span class="label">Image</span>
			<!-- svelte-ignore a11y-no-static-element-interactions -->
			<div
				class="dropzone"
				class:over={dragOver}
				class:has-image={!!imgUrl}
				on:dragover|preventDefault={() => (dragOver = true)}
				on:dragleave={() => (dragOver = false)}
				on:drop|preventDefault={onDrop}
			>
				{#if uploading}
					<span class="muted">Uploading…</span>
				{:else if imgUrl}
					<img src={imgUrl} alt="Uploaded" />
					<button type="button" class="secondary small change" on:click={() => fileInput.click()}>
						Change image
					</button>
				{:else}
					<Icon name="upload" size="2rem" />
					<span>Drag a photo here, or</span>
					<button type="button" class="secondary small" on:click={() => fileInput.click()}>
						Choose a file
					</button>
					<span class="muted hint">JPEG, PNG or WebP · up to 10 MB</span>
				{/if}
			</div>
			<input
				bind:this={fileInput}
				class="sr-only"
				type="file"
				accept={ACCEPTED.join(',')}
				on:change={(e) => upload(e.currentTarget.files?.[0])}
			/>
		</div>

		<div class="field">
			<label for="title">Title</label>
			<input id="title" type="text" bind:value={title} maxlength="120" required />
		</div>

		<div class="field">
			<label for="body">Text</label>
			<textarea id="body" rows="6" bind:value={body} required />
		</div>
	</form>

	{#if imgUrl}
		<div class="preview">
			<span class="label">Preview (as it appears on hover)</span>
			<div class="post-card">
				<img src={imgUrl} alt="" />
				<div class="overlay">
					<h2>{title || 'Title'}</h2>
					<h5>{new Date().toLocaleDateString()}</h5>
					<p>{body || 'Text…'}</p>
				</div>
			</div>
		</div>
	{/if}

	<svelte:fragment slot="footer">
		<button class="secondary" on:click={() => (creating = false)}>Cancel</button>
		<button type="submit" form="new-post" disabled={!canPublish}>
			{publishing ? 'Publishing…' : 'Publish post'}
		</button>
	</svelte:fragment>
</Drawer>

<style lang="scss">
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
		gap: 1rem;
	}
	.post {
		display: flex;
		flex-direction: column;
		padding: 0;
		overflow: hidden;
		&[aria-busy='true'] {
			opacity: 0.6;
		}
	}
	.thumb {
		aspect-ratio: 4 / 3;
		background: var(--color-bg-2);
		& img {
			width: 100%;
			height: 100%;
			object-fit: cover;
			display: block;
		}
	}
	.text {
		flex: 1;
		padding: 1rem 1.25rem 0.5rem;
		& h2 {
			font-size: 1.1rem;
		}
		& p {
			margin: 0.5rem 0 0 0;
			font-size: 0.9rem;
			color: var(--color-text-muted);
			display: -webkit-box;
			-webkit-line-clamp: 3;
			-webkit-box-orient: vertical;
			overflow: hidden;
		}
	}
	.date {
		font-size: 0.85rem;
	}
	.post footer {
		display: flex;
		justify-content: flex-end;
		padding: 0.75rem 1.25rem 1rem;
	}

	.field > .label,
	.preview > .label {
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 1px;
		text-transform: uppercase;
		color: var(--color-text-muted);
	}
	.dropzone {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		align-items: center;
		justify-content: center;
		min-height: 13rem;
		padding: 1.5rem;
		text-align: center;
		border: 0.11rem dashed var(--color-text-muted);
		border-radius: var(--radius);
		background: var(--color-glass);
		transition: border-color 0.15s, background 0.15s;
		&.over {
			border-color: var(--color-theme-1);
			background: rgba(47, 128, 237, 0.12);
		}
		&.has-image {
			padding: 0;
			border-style: solid;
			overflow: hidden;
		}
		& img {
			width: 100%;
			max-height: 18rem;
			object-fit: cover;
			display: block;
		}
		& .change {
			position: absolute;
			right: 0.75rem;
			bottom: 0.75rem;
			background: rgba(0, 0, 0, 0.6);
		}
		& .hint {
			font-size: 0.8rem;
		}
	}

	/* Mirrors the public site's PostCard with its hover overlay shown. */
	.preview {
		margin-top: 0.5rem;
		& .label {
			display: block;
			margin-bottom: 0.6rem;
		}
	}
	.post-card {
		position: relative;
		overflow: hidden;
		border-radius: 5px;
		max-height: 20rem;
		& img {
			width: 100%;
			height: 20rem;
			object-fit: cover;
			display: block;
		}
	}
	.overlay {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		padding: 1.5rem 2rem;
		overflow: auto;
		background: rgba(57, 57, 57, 0.7);
		& h2 {
			font-size: 1.2rem;
			margin-bottom: 0.6rem;
		}
		& h5 {
			margin: 0 0 0.8rem 0;
		}
		& p {
			margin: 0;
			white-space: pre-line;
		}
	}
</style>
