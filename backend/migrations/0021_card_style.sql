-- The look of a public page's card, one of the card styles levels unlock (see
-- `game::rewards`). Sharing keeps it unless a new one is picked.
ALTER TABLE public_profiles ADD COLUMN card_style TEXT NOT NULL DEFAULT 'classic';
