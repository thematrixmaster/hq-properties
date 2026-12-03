// Shapes returned by the Rocket API (backend/src/*.rs).

export type Page<T> = { data: T[]; size: number };

export type Review = {
	id: number;
	first_name: string;
	last_name: string;
	body: string;
	anonymous: boolean;
	published: boolean;
	created_at: string;
	updated_at: string;
};

export type ReviewChanges = Pick<
	Review,
	'first_name' | 'last_name' | 'body' | 'anonymous' | 'published'
>;

export type Post = {
	id: number;
	img_url: string;
	title: string;
	body: string;
	created_at: string;
	updated_at: string;
};

export type ContactMessage = {
	id: number;
	name: string;
	email: string;
	phone: string;
	body: string;
	created_at: string;
};

export type Buyer = {
	id: number;
	first_name: string;
	last_name: string;
	email: string;
	phone: string | null;
	buy_period: string;
	home_type: string;
	bedrooms: string;
	location: string;
	other: string | null;
	created_at: string;
};

export type Seller = {
	id: number;
	first_name: string;
	last_name: string;
	email: string;
	phone: string | null;
	address: string;
	postal_code: string | null;
	city: string;
	sell_period: string;
	other: string | null;
	created_at: string;
};

export type InboxItem =
	| { kind: 'contact'; data: ContactMessage }
	| { kind: 'buyer'; data: Buyer }
	| { kind: 'seller'; data: Seller };

export type InboxKind = InboxItem['kind'];

export type Stats = {
	pending_reviews: number;
	published_reviews: number;
	posts: number;
	inbox_total: number;
	inbox_last_7_days: number;
};
