-- Testimonials are now screened in the admin panel before they appear on the site.
ALTER TABLE reviews ADD COLUMN updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;

-- Every testimonial submitted before moderation existed was already shown on the
-- public site, so keep them visible by marking them published.
UPDATE reviews SET published = TRUE;
