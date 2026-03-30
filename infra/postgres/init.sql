-- Docker entrypoint init script
-- Runs migrations on first container start

\i /docker-entrypoint-initdb.d/migrations/001_initial.sql
