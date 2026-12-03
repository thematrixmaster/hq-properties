<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { fly, fade } from 'svelte/transition';
	import Icon from '$lib/components/Icon.svelte';

	export let open = false;
	export let title = '';

	const dispatch = createEventDispatcher<{ close: void }>();
	const close = () => dispatch('close');
</script>

<svelte:window on:keydown={(e) => open && e.key === 'Escape' && close()} />

{#if open}
	<!-- svelte-ignore a11y-click-events-have-key-events a11y-no-static-element-interactions -->
	<div class="backdrop" transition:fade={{ duration: 150 }} on:click={close} />
	<aside
		class="drawer"
		role="dialog"
		aria-modal="true"
		aria-label={title}
		transition:fly={{ x: 480, duration: 200 }}
	>
		<header>
			<h2>{title}</h2>
			<button class="ghost icon" aria-label="Close" on:click={close}><Icon name="close" /></button>
		</header>
		<div class="content">
			<slot />
		</div>
		{#if $$slots.footer}
			<footer>
				<slot name="footer" />
			</footer>
		{/if}
	</aside>
{/if}

<style lang="scss">
	.backdrop {
		z-index: 30;
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.55);
	}
	.drawer {
		z-index: 31;
		position: fixed;
		top: 0;
		right: 0;
		bottom: 0;
		width: min(36rem, 100vw);
		display: flex;
		flex-direction: column;
		background: var(--color-bg-0);
		border-left: 1px solid var(--color-line);
		box-shadow: -12px 0 32px rgba(0, 0, 0, 0.4);
	}
	header,
	footer {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		padding: 1rem 1.5rem;
	}
	header {
		justify-content: space-between;
		border-bottom: 1px solid var(--color-line);
		& h2 {
			text-transform: uppercase;
		}
	}
	footer {
		justify-content: flex-end;
		flex-wrap: wrap;
		border-top: 1px solid var(--color-line);
	}
	.content {
		flex: 1;
		overflow-y: auto;
		padding: 1.5rem;
	}
	.icon {
		padding: 0.4rem;
	}
</style>
