-- Seed script to populate CRM tables with 5 items each

BEGIN;

-- 1. Users (5 items)
INSERT INTO users (name, email, password_hash, role, created_at) VALUES
(
    'Alice Vance',
    'alice.vance@acme-crm.io',
    '$2b$12$EixZaYVK1fsbw1ZfbX3OXePaWxn96p36WQoeG6Lruj3vjPGga31lW',
    'admin',
    '2026-01-10 09:00:00+00'
),
(
    'Marcus Thorne',
    'marcus.thorne@acme-crm.io',
    '$2b$12$KIX9v8Y7z6W5v4U3t2S1rO.p9q8r7s6t5u4v3w2x1y0z9A8B7C6D5',
    'member',
    '2026-01-15 10:30:00+00'
),
(
    'Elena Rostova',
    'elena.rostova@acme-crm.io',
    '$2b$12$L9m8N7b6V5c4X3z2A1s0d.f9g8h7j6k5l4z3x2c1v0b9n8m7q6w5e',
    'member',
    '2026-02-01 14:15:00+00'
),
(
    'David Chen',
    'david.chen@acme-crm.io',
    '$2b$12$P0o9I8u7Y6t5R4e3W2q1a.s9d8f7g6h5j4k3l2z1x0c9v8b7n6m5q',
    'member',
    '2026-02-18 11:45:00+00'
),
(
    'Sophia Alverez',
    'sophia.alverez@acme-crm.io',
    '$2b$12$M1n2B3v4C5x6Z7a8S9d0f.g1h2j3k4l5q6w7e8r9t0y1u2i3o4p5a',
    'admin',
    '2026-03-05 08:20:00+00'
);

-- 2. Leads (5 items)
INSERT INTO leads (
    name, email, company, phone, source, stage, status, created_at
) VALUES
(
    'Liam O''Connor',
    'liam@northstarlogistics.com',
    'Northstar Logistics',
    '+1-555-0101',
    'website',
    'new',
    'active',
    '2026-11-01 10:12:00+00'
),
(
    'Maya Lin',
    'mlin@veridianhealth.org',
    'Veridian Health',
    '+1-555-0102',
    'referral',
    'qualified',
    'active',
    '2026-11-05 15:40:00+00'
),
(
    'Julian Mercer',
    'jmercer@solarisenergy.co',
    'Solaris Energy',
    '+1-555-0103',
    'social media',
    'contacted',
    'active',
    '2026-11-12 09:05:00+00'
),
(
    'Clara Oswald',
    'coswald@timelessmedia.net',
    'Timeless Media',
    '+1-555-0104',
    'email',
    'unqualified',
    'inactive',
    '2026-11-18 16:50:00+00'
),
(
    'Henrik Lindqvist',
    'henrik@nordicdesign.se',
    'Nordic Design Studio',
    '+46-8-555-0105',
    'other',
    'qualified',
    'active',
    '2026-11-25 13:25:00+00'
);

-- 3. Customers (5 items)
INSERT INTO customers (name, email, company, phone, notes, created_at) VALUES
(
    'Victoria Sterling',
    'v.sterling@sterlingcapital.com',
    'Sterling Capital',
    '+1-555-0201',
    'Enterprise tier client; prefers quarterly executive reviews.',
    '2026-04-12 09:30:00+00'
),
(
    'Rajesh Patel',
    'rpatel@apexcloud.io',
    'Apex Cloud Systems',
    '+1-555-0202',
    'Migrated from legacy CRM; high expansion potential.',
    '2026-05-20 14:10:00+00'
),
(
    'Hannah Abbott',
    'habbott@greenleafretail.com',
    'Greenleaf Retail',
    '+1-555-0203',
    'Key contact for all 14 regional store branches.',
    '2026-06-15 11:00:00+00'
),
(
    'Mateo Silva',
    'msilva@andesmining.cl',
    'Andes Mining Corp',
    '+56-2-555-0204',
    'Requires custom compliance reporting and SLA guarantees.',
    '2026-08-03 16:45:00+00'
),
(
    'Nadia Kowalski',
    'n.kowalski@balticfreight.pl',
    'Baltic Freight Lines',
    '+48-22-555-0205',
    'Renewed annual contract early; interested in API add-ons.',
    '2026-09-19 10:20:00+00'
);

-- 4. Deals (5 items - referencing customers 1 to 5)
INSERT INTO deals (
    name, amount, customer_id, stage, expected_close, created_at
) VALUES
(
    'Sterling Capital Enterprise License',
    75000.00,
    1,
    'won',
    '2026-10-15',
    '2026-09-01 09:00:00+00'
),
(
    'Apex Cloud Multi-Seat Expansion',
    42500.50,
    2,
    'negotiation',
    '2026-12-18',
    '2026-10-10 11:30:00+00'
),
(
    'Greenleaf POS Integration Rollout',
    28000.00,
    3,
    'proposal',
    '2027-01-15',
    '2026-11-02 14:00:00+00'
),
(
    'Andes Mining Custom Compliance Module',
    64000.00,
    4,
    'qualified',
    '2027-02-28',
    '2026-11-14 16:20:00+00'
),
(
    'Baltic Freight Analytics Add-On',
    15000.00,
    5,
    'lost',
    '2026-11-30',
    '2026-10-22 13:10:00+00'
);

-- 5. Activities (5 items - referencing users 1 to 5)
INSERT INTO activities (
    title,
    related_to,
    activity_type,
    due_at,
    status,
    notes,
    created_by,
    created_at
) VALUES
(
    'Q4 Executive Alignment Call',
    'Sterling Capital',
    'call',
    '2026-12-05 15:00:00+00',
    'pending',
    'Review Q4 usage metrics and discuss 2027 roadmap.',
    1,
    '2026-11-28 09:00:00+00'
),
(
    'Contract Redline Review',
    'Apex Cloud Systems',
    'meeting',
    '2026-12-08 17:00:00+00',
    'pending',
    'Meet with legal and procurement to finalize seat pricing.',
    2,
    '2026-11-29 10:15:00+00'
),
(
    'Send Revised Proposal Deck',
    'Greenleaf Retail',
    'email',
    '2026-12-01 12:00:00+00',
    'completed',
    'Sent updated timeline and volume discount breakdown.',
    3,
    '2026-11-27 14:30:00+00'
),
(
    'Technical Security Questionnaire',
    'Andes Mining Corp',
    'task',
    '2026-12-12 18:00:00+00',
    'pending',
    'Complete ISO-27001 and data residency sections.',
    4,
    '2026-11-30 11:45:00+00'
),
(
    'Post-Mortem Follow-Up',
    'Baltic Freight Lines',
    'call',
    '2026-12-02 14:00:00+00',
    'completed',
    'Confirmed budget freeze was primary reason for deal loss; revisit in Q2.',
    5,
    '2026-12-01 08:50:00+00'
);

-- 6. Reports (5 items - referencing users 1 to 5)
INSERT INTO reports (
    title, date_from, date_to, format, created_by, created_at
) VALUES
(
    'Q1 2026 Lead Acquisition Summary',
    '2026-01-01',
    '2026-03-31',
    'pdf',
    1,
    '2026-04-02 09:15:00+00'
),
(
    'H1 2026 Closed-Won Revenue',
    '2026-01-01',
    '2026-06-30',
    'csv',
    2,
    '2026-07-03 11:00:00+00'
),
(
    'Q3 2026 Sales Rep Activity Audit',
    '2026-07-01',
    '2026-09-30',
    'pdf',
    3,
    '2026-10-04 14:40:00+00'
),
(
    'October 2026 Pipeline Velocity',
    '2026-10-01',
    '2026-10-31',
    'csv',
    4,
    '2026-11-01 16:05:00+00'
),
(
    'November 2026 Conversion Funnel',
    '2026-11-01',
    '2026-11-30',
    'pdf',
    5,
    '2026-12-01 10:30:00+00'
);

COMMIT;
