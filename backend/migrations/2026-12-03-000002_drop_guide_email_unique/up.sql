-- A returning visitor who requests a guide again used to hit this constraint and
-- their submission was silently lost. Keep every request.
ALTER TABLE buyers DROP CONSTRAINT IF EXISTS uq_buyer_email;
ALTER TABLE sellers DROP CONSTRAINT IF EXISTS uq_seller_email;
