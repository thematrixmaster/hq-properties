<script lang="ts">
	import '$lib/styles.scss';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { auth, refreshStats } from '$lib/api';
	import { session, stats, notifyError } from '$lib/stores';
	import Alert from '$lib/components/Alert.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import type { IconName } from '$lib/components/Icon.svelte';

	const nav: { href: string; label: string; icon: IconName }[] = [
		{ href: '/', label: 'Dashboard', icon: 'dashboard' },
		{ href: '/reviews', label: 'Testimonials', icon: 'reviews' },
		{ href: '/posts', label: 'Posts', icon: 'posts' },
		{ href: '/inbox', label: 'Inbox', icon: 'inbox' }
	];

	let menuOpen = false;

	// After a client-side redirect the path can be '/login/', so ignore a trailing slash.
	$: isLogin = $page.url.pathname.replace(/\/+$/, '') === '/login';
	$: isActive = (href: string) =>
		href === '/' ? $page.url.pathname === '/' : $page.url.pathname.startsWith(href);

	// Close the mobile menu whenever the route changes.
	$: $page.url.pathname, (menuOpen = false);

	// Not logged in → login page; logged in on the login page → dashboard.
	$: if ($session === 'out' && !isLogin) goto('/login');
	$: if ($session === 'in' && isLogin) goto('/');
	$: if ($session === 'in' && !$stats) refreshStats().catch(notifyError);

	onMount(async () => {
		try {
			await auth.me();
			session.set('in');
		} catch (_e) {
			session.set('out');
		}
	});

	async function logout() {
		try {
			await auth.logout();
		} finally {
			stats.set(undefined);
			session.set('out');
		}
	}
</script>

<svelte:head>
	<title>HQ Properties · Admin</title>
</svelte:head>

<Alert />
<ConfirmDialog />

{#if isLogin}
	<slot />
{:else if $session === 'in'}
	<div class="shell">
		<aside class:open={menuOpen}>
			<div class="top">
				<a class="logo" href="/">
					<span class="name">Hong Qu</span>
					<span class="sub">Properties</span>
					<span class="tag">Admin</span>
				</a>
				<button
					class="ghost menu-toggle"
					aria-label="Menu"
					aria-expanded={menuOpen}
					on:click={() => (menuOpen = !menuOpen)}
				>
					<Icon name={menuOpen ? 'close' : 'menu'} size="1.5rem" />
				</button>
			</div>

			<nav>
				{#each nav as item}
					<a href={item.href} class:active={isActive(item.href)}>
						<Icon name={item.icon} />
						<span>{item.label}</span>
						{#if item.href === '/reviews' && $stats?.pending_reviews}
							<span class="badge" title="Testimonials awaiting approval">
								{$stats.pending_reviews}
							</span>
						{/if}
					</a>
				{/each}
			</nav>

			<div class="bottom">
				<a href="https://www.hqproperties.ca" target="_blank" rel="noreferrer">
					<Icon name="external" /> <span>View website</span>
				</a>
				<button class="ghost" on:click={logout}><Icon name="logout" /> Log out</button>
			</div>
		</aside>

		<main>
			<slot />
		</main>
	</div>
{:else}
	<div class="loading" aria-busy="true">Loading…</div>
{/if}

<style lang="scss">
	.shell {
		display: grid;
		grid-template-columns: var(--sidebar-width) 1fr;
		min-height: 100vh;
	}

	aside {
		position: sticky;
		top: 0;
		height: 100vh;
		display: flex;
		flex-direction: column;
		gap: 2rem;
		padding: 2rem 1.25rem 1.5rem;
		background: var(--color-bg-2);
		border-right: 1px solid var(--color-line);
	}

	.top {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
	}
	.menu-toggle {
		display: none;
		padding: 0.3rem;
	}

	nav {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		flex: 1;
	}
	nav a,
	.bottom a,
	.bottom button {
		display: flex;
		align-items: center;
		min-width: 0;
		gap: 0.75rem;
		padding: 0.65rem 0.75rem;
		font-weight: 700;
		font-size: 0.95rem;
		color: var(--color-text-muted);
		text-decoration: none;
		border-radius: var(--radius);
		border-left: 0.2rem solid transparent;
	}
	nav a:hover,
	.bottom a:hover {
		color: var(--color-text);
		background: var(--color-glass);
	}
	nav a.active {
		color: var(--color-text);
		background: var(--color-glass-strong);
		border-left-color: var(--color-theme-1);
	}
	.badge {
		margin-left: auto;
		flex: none;
		min-width: 1.5rem;
		padding: 0.05rem 0.45rem;
		font-size: 0.75rem;
		text-align: center;
		border-radius: 999px;
		color: var(--color-bg-0);
		background: var(--color-pending);
	}
	.bottom {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		border-top: 1px solid var(--color-line);
		padding-top: 1rem;
		& button {
			justify-content: flex-start;
			border: none;
		}
	}

	main {
		min-width: 0;
		width: 100%;
		max-width: var(--content-max);
		/* Centre the content instead of letting it hug the sidebar on wide screens. */
		margin-inline: auto;
		padding: var(--page-pad-y) var(--page-pad-x) 4rem;
	}

	.loading {
		display: grid;
		place-items: center;
		min-height: 100vh;
		color: var(--color-text-muted);
	}

	/* Phones and tablets: the sidebar becomes a sticky top bar with a dropdown.
	   Below 1024px a 15rem sidebar left too little room for the data tables. */
	@media (max-width: 1024px) {
		.shell {
			grid-template-columns: 1fr;
		}
		aside {
			z-index: 20;
			height: auto;
			gap: 0;
			padding: 0.85rem var(--page-pad-x);
			border-right: none;
			border-bottom: 1px solid var(--color-line);
		}
		.top {
			align-items: center;
		}
		.logo :global(.tag) {
			display: none;
		}
		.logo :global(.name) {
			font-size: 1.35rem;
		}
		.logo :global(.sub) {
			font-size: 0.85rem;
			margin-top: 0.1rem;
		}
		.menu-toggle {
			display: inline-flex;
		}
		nav,
		.bottom {
			display: none;
		}
		/* The menu drops over the page rather than pushing it down. */
		aside.open nav,
		aside.open .bottom {
			display: flex;
			margin-top: 1rem;
		}
		main {
			padding: var(--page-pad-y) var(--page-pad-x) 3rem;
		}
	}
</style>
