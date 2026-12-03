import type { InboxItem } from './types';

/** The API returns UTC timestamps without a zone ("2024-05-01T13:45:00.123"). */
export const parseDate = (s: string) => new Date(/[zZ]|[+-]\d\d:?\d\d$/.test(s) ? s : s + 'Z');

export const formatDate = (s: string) =>
	parseDate(s).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });

export const formatDateTime = (s: string) =>
	parseDate(s).toLocaleString(undefined, {
		year: 'numeric',
		month: 'short',
		day: 'numeric',
		hour: 'numeric',
		minute: '2-digit'
	});

/** "3 hours ago", falling back to a date after a week. */
export function timeAgo(s: string) {
	const seconds = (Date.now() - parseDate(s).getTime()) / 1000;
	if (seconds < 60) return 'just now';
	const minutes = seconds / 60;
	if (minutes < 60) return `${Math.floor(minutes)} min ago`;
	const hours = minutes / 60;
	if (hours < 24) return `${Math.floor(hours)} h ago`;
	const days = hours / 24;
	if (days < 7) return `${Math.floor(days)} d ago`;
	return formatDate(s);
}

export const kindLabel: Record<InboxItem['kind'], string> = {
	contact: 'Message',
	buyer: 'Buyer guide',
	seller: 'Seller guide'
};

export function inboxName(item: InboxItem) {
	return item.kind === 'contact'
		? item.data.name
		: `${item.data.first_name} ${item.data.last_name}`.trim();
}

export function inboxSummary(item: InboxItem) {
	switch (item.kind) {
		case 'contact':
			return item.data.body;
		case 'buyer':
			return [item.data.home_type, item.data.location, item.data.buy_period]
				.filter(Boolean)
				.join(' · ');
		case 'seller':
			return [`${item.data.address}, ${item.data.city}`, item.data.sell_period]
				.filter(Boolean)
				.join(' · ');
	}
}

/** All fields of a submission as label/value rows for the detail view. */
export function inboxFields(item: InboxItem): [string, string][] {
	const rows: [string, string | null | undefined][] =
		item.kind === 'contact'
			? [
					['Name', item.data.name],
					['Email', item.data.email],
					['Phone', item.data.phone]
			  ]
			: item.kind === 'buyer'
			? [
					['Name', inboxName(item)],
					['Email', item.data.email],
					['Phone', item.data.phone],
					['Looking to buy', item.data.buy_period],
					['Home type', item.data.home_type],
					['Bedrooms', item.data.bedrooms],
					['Location', item.data.location]
			  ]
			: [
					['Name', inboxName(item)],
					['Email', item.data.email],
					['Phone', item.data.phone],
					['Address', item.data.address],
					['Postal code', item.data.postal_code],
					['City', item.data.city],
					['Looking to sell', item.data.sell_period]
			  ];
	return rows.filter((r): r is [string, string] => !!r[1] && r[1].trim() !== '');
}

export function inboxMessage(item: InboxItem) {
	return item.kind === 'contact' ? item.data.body : item.data.other ?? '';
}
