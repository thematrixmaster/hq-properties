ALTER TABLE buyers ADD CONSTRAINT uq_buyer_email UNIQUE (email);
ALTER TABLE sellers ADD CONSTRAINT uq_seller_email UNIQUE (email);
