<script lang="ts">
	export let size: number;
	export let limit: number;
	export let offset: number;
	export let onPage: (offset: number) => void;

	$: start = size === 0 ? 0 : offset + 1;
	$: end = Math.min(offset + limit, size);
	$: hasPrev = offset > 0;
	$: hasNext = offset + limit < size;
</script>

{#if size > limit}
	<nav class="pagination" aria-label="Pagination">
		<span class="muted">{start}–{end} of {size}</span>
		<button class="secondary small" disabled={!hasPrev} on:click={() => onPage(offset - limit)}>
			Previous
		</button>
		<button class="secondary small" disabled={!hasNext} on:click={() => onPage(offset + limit)}>
			Next
		</button>
	</nav>
{/if}

<style>
	.pagination {
		display: flex;
		gap: 0.5rem;
		align-items: center;
		justify-content: flex-end;
		margin-top: 1.5rem;
	}
	span {
		margin-right: 0.5rem;
		font-size: 0.9rem;
	}
</style>
