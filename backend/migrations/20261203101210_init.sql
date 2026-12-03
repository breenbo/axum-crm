-- Add migration script here

CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'member' CHECK (role IN (
        'admin',
        'member'
    )),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE leads (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL DEFAULT '',
    company TEXT NOT NULL DEFAULT '',
    phone TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'website' CHECK (
        source IN ('website', 'referral', 'social media', 'email', 'other')
    ),
    stage TEXT NOT NULL DEFAULT 'new' CHECK (
        stage IN ('new', 'contacted', 'qualified', 'unqualified')
    ),
    status TEXT NOT NULL DEFAULT 'active' CHECK (
        status IN ('active', 'inactive')
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE customers (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL DEFAULT '',
    company TEXT NOT NULL DEFAULT '',
    phone TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE deals (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    amount DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (amount >= 0),
    customer_id BIGINT REFERENCES customers (id) ON DELETE CASCADE,
    stage TEXT NOT NULL DEFAULT 'new' CHECK (
        stage IN ('new', 'qualified', 'proposal', 'negotiation', 'lost', 'won')
    ),
    expected_close DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE activities (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    related_to TEXT NOT NULL DEFAULT '',
    activity_type TEXT NOT NULL DEFAULT 'call' CHECK (
        activity_type IN ('call', 'meeting', 'email', 'task')
    ),
    due_at TIMESTAMPTZ,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (
        status IN ('pending', 'completed')
    ),
    notes TEXT NOT NULL DEFAULT '',
    created_by BIGINT REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE reports (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    date_from DATE NOT NULL,
    date_to DATE NOT NULL
    CHECK (date_from <= date_to),
    format TEXT NOT NULL DEFAULT 'pdf' CHECK (format IN ('pdf', 'csv')),
    created_by BIGINT REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_leads_created_at ON leads (created_at);
CREATE INDEX idx_deals_stage ON deals (stage);
CREATE INDEX idx_customers_deals ON customers (id);
CREATE INDEX idx_activities_due_at ON activities (due_at);
