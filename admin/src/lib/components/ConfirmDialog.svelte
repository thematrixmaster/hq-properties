<script lang="ts">
	import { confirmRequest } from '$lib/stores';

	let confirmBtn: HTMLButtonElement;

	const close = (ok: boolean) => {
		$confirmRequest?.resolve(ok);
		confirmRequest.set(undefined);
	};

	$: if ($confirmRequest && confirmBtn) confirmBtn.focus();
</script>

<svelte:window on:keydown={(e) => $confirmRequest && e.key === 'Escape' && close(false)} />

{#if $confirmRequest}
	<!-- svelte-ignore a11y-click-events-have-key-events a11y-no-static-element-interactions -->
	<div class="backdrop" on:click|self={() => close(false)}>
		<div class="dialog card" role="alertdialog" aria-modal="true" aria-labelledby="confirm-title">
			<h2 id="confirm-title">{$confirmRequest.title}</h2>
			<p>{$confirmRequest.message}</p>
			<div class="actions">
				<button class="secondary" on:click={() => close(false)}>Cancel</button>
				<button class="danger" bind:this={confirmBtn} on:click={() => close(true)}>
					{$confirmRequest.confirmLabel}
				</button>
			</div>
		</div>
	</div>
{/if}

<style lang="scss">
	.backdrop {
		z-index: 40;
		position: fixed;
		inset: 0;
		display: grid;
		place-items: center;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.6);
	}
	.dialog {
		width: min(26rem, 100%);
		background: var(--color-bg-2);
		& h2 {
			margin-bottom: 0.75rem;
		}
	}
	.actions {
		display: flex;
		gap: 0.6rem;
		justify-content: flex-end;
	}
</style>
