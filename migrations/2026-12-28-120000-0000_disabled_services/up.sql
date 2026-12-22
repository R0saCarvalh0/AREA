CREATE TABLE disabled_services (
  name VARCHAR(255) PRIMARY KEY,
  disabled_by UUID REFERENCES users(id) ON DELETE SET NULL,
  message TEXT NOT NULL,
  disabled_at TIMESTAMPTZ NOT NULL
);

ALTER TABLE admin_actions ALTER COLUMN target_mail DROP NOT NULL;
ALTER TABLE admin_actions ADD COLUMN target_service VARCHAR(255);
