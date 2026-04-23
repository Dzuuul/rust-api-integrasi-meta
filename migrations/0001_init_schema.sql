-- Migration: 0001_init_schema.sql
-- Full schema for api-integrasi-meta

-- ─── Custom Types ─────────────────────────────────────────────────────────────

CREATE TYPE message_direction AS ENUM ('outbound', 'inbound');
CREATE TYPE message_status AS ENUM ('pending', 'sent', 'delivered', 'read', 'failed');
CREATE TYPE message_type AS ENUM (
    'text', 'template', 'image', 'video', 'audio',
    'document', 'sticker', 'location', 'contacts',
    'interactive', 'reaction', 'unknown'
);

-- ─── contacts ────────────────────────────────────────────────────────────────

CREATE TABLE contacts (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    phone_number VARCHAR(20) NOT NULL UNIQUE,
    name         VARCHAR(255),
    wa_id        VARCHAR(50),
    profile_name VARCHAR(255),
    is_blocked   BOOLEAN NOT NULL DEFAULT FALSE,
    metadata     JSONB,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_contacts_phone ON contacts (phone_number);
CREATE INDEX idx_contacts_wa_id ON contacts (wa_id);

-- ─── messages ────────────────────────────────────────────────────────────────

CREATE TABLE messages (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    wa_message_id  VARCHAR(100) UNIQUE,
    contact_id     UUID NOT NULL REFERENCES contacts (id) ON DELETE RESTRICT,
    phone_number   VARCHAR(20) NOT NULL,
    direction      message_direction NOT NULL,
    message_type   message_type NOT NULL DEFAULT 'text',
    status         message_status NOT NULL DEFAULT 'pending',
    content        JSONB NOT NULL DEFAULT '{}',
    template_name  VARCHAR(255),
    category       VARCHAR(50),          -- marketing | utility | authentication | service
    error_message  TEXT,
    sent_at        TIMESTAMPTZ,
    delivered_at   TIMESTAMPTZ,
    read_at        TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_messages_wa_id     ON messages (wa_message_id);
CREATE INDEX idx_messages_phone     ON messages (phone_number);
CREATE INDEX idx_messages_contact   ON messages (contact_id);
CREATE INDEX idx_messages_status    ON messages (status);
CREATE INDEX idx_messages_direction ON messages (direction);
CREATE INDEX idx_messages_created   ON messages (created_at DESC);
-- Composite for the most common API filter pattern
CREATE INDEX idx_messages_phone_created ON messages (phone_number, created_at DESC);

-- ─── message_status_history ──────────────────────────────────────────────────
-- Immutable append-only log of every status transition.

CREATE TABLE message_status_history (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    message_id    UUID NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
    wa_message_id VARCHAR(100),
    status        message_status NOT NULL,
    recorded_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_status_history_message ON message_status_history (message_id);

-- ─── cost_logs ───────────────────────────────────────────────────────────────

CREATE TABLE cost_logs (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    message_id   UUID NOT NULL UNIQUE REFERENCES messages (id) ON DELETE CASCADE,
    phone_number VARCHAR(20) NOT NULL,
    category     VARCHAR(50) NOT NULL DEFAULT 'service',
    cost_usd     NUMERIC(10, 6) NOT NULL DEFAULT 0,
    billed_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_cost_logs_billed_at ON cost_logs (billed_at DESC);
CREATE INDEX idx_cost_logs_category  ON cost_logs (category);
CREATE INDEX idx_cost_logs_phone     ON cost_logs (phone_number);

-- ─── api_keys (future multi-key support) ────────────────────────────────────

CREATE TABLE api_keys (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key_hash    VARCHAR(255) NOT NULL UNIQUE,
    label       VARCHAR(100),
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    last_used   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at  TIMESTAMPTZ
);

-- ─── Auto-update updated_at trigger ─────────────────────────────────────────

CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_messages_updated_at
    BEFORE UPDATE ON messages
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER trg_contacts_updated_at
    BEFORE UPDATE ON contacts
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
