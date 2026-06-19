-- Add migration script here
CREATE TABLE IF NOT EXISTS user_signup_stats (
    id         BIGSERIAL   PRIMARY KEY,
    period     VARCHAR(10) NOT NULL CHECK (period IN ('daily', 'weekly', 'monthly')),
    period_at  DATE        NOT NULL,
    count      BIGINT      NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (period, period_at)
);
