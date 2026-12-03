<script lang="ts">
	import { onDestroy } from 'svelte';
	import { alert } from '$lib/stores';
	import type { Alert } from '$lib/stores';

	let timeout: ReturnType<typeof setTimeout>;
	let current: Alert | undefined;

	const show = (a: Alert | undefined) => {
		clearTimeout(timeout);
		current = a;
		if (a) timeout = setTimeout(() => alert.set(undefined), a.ms ?? 3500);
	};

	$: show($alert);
	onDestroy(() => clearTimeout(timeout));
</script>

{#if current}
	<button
		class={`toast ${current.mode}`}
		role={current.mode === 'danger' ? 'alert' : 'status'}
		on:click={() => alert.set(undefined)}
	>
		{current.msg}
	</button>
{/if}

<style lang="scss">
	.toast {
		z-index: 50;
		position: fixed;
		top: 1.25rem;
		right: 1.25rem;
		max-width: min(28rem, calc(100vw - 2.5rem));
		white-space: normal;
		text-align: left;
		justify-content: flex-start;
		padding: 0.75rem 1.1rem;
		font-weight: 700;
		background: rgb(31 41 55);
		border: 1px solid currentColor;
		box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);

		&:hover:not(:disabled) {
			box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
		}
	}
	.success {
		color: rgb(49 196 141);
	}
	.danger {
		color: rgb(249 128 128);
	}
</style>
