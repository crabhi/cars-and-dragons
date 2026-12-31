-- Tools now call it a reason, and most require it.
ALTER TABLE call_log RENAME COLUMN why TO reason;
