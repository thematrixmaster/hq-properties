<script lang="ts">
	export let title: string;
	export let subtitle = '';
</script>

<header>
	<div>
		<h1>{title}</h1>
		{#if subtitle}<p class="muted">{subtitle}</p>{/if}
	</div>
	<div class="actions"><slot /></div>
</header>

<style lang="scss">
	header {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		align-items: flex-end;
		justify-content: space-between;
		padding-bottom: 1.25rem;
		margin-bottom: 1.5rem;
		border-bottom: 1px solid var(--color-line);
	}
	p {
		margin: 0.4rem 0 0 0;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.6rem;
		align-items: center;
	}
</style>
