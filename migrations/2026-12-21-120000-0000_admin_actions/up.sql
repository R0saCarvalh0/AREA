CREATE TABLE admin_actions (
  id UUID PRIMARY KEY,
  admin_id UUID REFERENCES users(id) ON DELETE SET NULL,
  admin_mail VARCHAR(255) NOT NULL,
  target_id UUID REFERENCES users(id) ON DELETE SET NULL,
  target_mail VARCHAR(255) NOT NULL,
  action VARCHAR(50) NOT NULL,
  message TEXT,
  created_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX admin_actions_created_at_idx ON admin_actions(created_at DESC);
