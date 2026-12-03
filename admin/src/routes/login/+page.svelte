<script lang="ts">
	import { auth, ApiError } from '$lib/api';
	import { session } from '$lib/stores';

	let password = '';
	let error = '';
	let busy = false;

	async function submit() {
		if (!password) return;
		busy = true;
		error = '';
		try {
			await auth.login(password);
			password = '';
			session.set('in'); // the layout redirects to the dashboard
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'Something went wrong. Please try again.';
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head>
	<title>Log in · HQ Properties Admin</title>
</svelte:head>

<div class="hero">
	<form class="card" on:submit|preventDefault={submit}>
		<div class="logo">
			<span class="name">Hong Qu</span>
			<span class="sub">Properties</span>
			<span class="tag">Admin</span>
		</div>

		<div class="field">
			<label for="password">Password</label>
			<!-- svelte-ignore a11y-autofocus -->
			<input
				id="password"
				type="password"
				autocomplete="current-password"
				bind:value={password}
				autofocus
				required
			/>
		</div>

		{#if error}
			<p class="error" role="alert">{error}</p>
		{/if}

		<button type="submit" disabled={busy || !password}>
			{busy ? 'Logging in…' : 'Log in'}
		</button>
	</form>
</div>

<style lang="scss">
	/* Same dark-gradient house photo as the public site's hero. */
	.hero {
		min-height: 100vh;
		display: grid;
		place-items: center;
		padding: 1.5rem;
		background-size: cover;
		background-position: center;
		background-image: linear-gradient(0deg, rgba(0, 0, 0, 0.55), rgba(0, 0, 0, 0.6)),
			url('$lib/images/bg.jpeg');
	}
	form {
		width: min(24rem, 100%);
		display: flex;
		flex-direction: column;
		padding: 2.5rem 2rem 2rem;
		background: rgba(35, 32, 32, 0.6);
	}
	.logo {
		margin-bottom: 2.5rem;
		& .name {
			font-size: 2.3rem;
		}
		& .sub {
			font-size: 1.3rem;
		}
	}
	button {
		width: 100%;
		margin-top: 0.5rem;
		padding: 0.7rem;
	}
	.error {
		color: rgb(249 128 128);
		font-weight: 700;
		margin: 0 0 0.75rem 0;
	}
</style>
