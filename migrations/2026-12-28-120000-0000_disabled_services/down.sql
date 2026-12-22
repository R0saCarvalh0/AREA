DELETE FROM admin_actions WHERE target_mail IS NULL;
ALTER TABLE admin_actions DROP COLUMN target_service;
ALTER TABLE admin_actions ALTER COLUMN target_mail SET NOT NULL;
DROP TABLE disabled_services;
