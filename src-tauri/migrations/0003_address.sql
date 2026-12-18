ALTER TABLE employees ADD COLUMN address TEXT
    CHECK (address IS NULL OR length(trim(address)) BETWEEN 1 AND 250);
