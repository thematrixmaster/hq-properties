<script lang="ts">
	// Mirrors the public site's list-mode ReviewCard (frontend/src/lib/components/ReviewCard.svelte)
	// over the site's background photo, so the owner sees exactly what visitors will see.
	import { formatDate } from '$lib/format';
	import type { Review } from '$lib/types';

	export let review: Review;

	$: name = review.anonymous ? 'Anonymous' : `${review.first_name} ${review.last_name}`.trim();
</script>

<div class="stage">
	<div class="review-card">
		<div class="header">
			<h2>{name || '—'}</h2>
			<h3>{formatDate(review.created_at)}</h3>
		</div>
		<p>{review.body || 'Testimonial text…'}</p>
	</div>
</div>

<style lang="scss">
	.stage {
		padding: 1.25rem;
		border-radius: var(--radius);
		background-size: cover;
		background-position: center;
		background-image: linear-gradient(0deg, rgba(0, 0, 0, 0.4), rgba(0, 0, 0, 0.45)),
			url('$lib/images/bg.jpeg');
	}
	.review-card {
		display: flex;
		flex-direction: column;
		padding: 1rem 1.5rem;
		backdrop-filter: blur(10px);
		background: rgba(255, 255, 255, 0.05);
	}
	.header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 1rem;
		margin-bottom: 0.5rem;
		& h2 {
			font-size: 1.3rem;
		}
		& h3 {
			font-weight: 600;
			white-space: nowrap;
		}
	}
	p {
		margin: 0;
		white-space: pre-line;
	}
</style>
