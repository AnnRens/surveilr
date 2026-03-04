-- Test Case: Line Comments with Semicolons
-- Validates that line comments (--) containing semicolons work correctly

CREATE TEMP TABLE test_line_comments (
    id INTEGER,
    value TEXT
);

-- This is a comment with a semicolon; should not split here
INSERT INTO test_line_comments VALUES (1, 'first'); -- inline comment; with semicolon

-- Multiple semicolons in comment; first; second; third;
INSERT INTO test_line_comments VALUES (2, 'second');

-- Comment mentioning SQL: SELECT * FROM users; DELETE FROM logs;
SELECT * FROM test_line_comments; -- query; get all rows;
