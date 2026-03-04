-- Test Case: String Literals with Semicolons
-- Validates that semicolons inside string literals don't cause splits

CREATE TEMP TABLE test_strings (
    id INTEGER,
    code TEXT,
    description TEXT
);

-- String literals containing semicolons
INSERT INTO test_strings VALUES
    (1, 'SELECT * FROM users;', 'SQL query as string'),
    (2, 'value1; value2; value3', 'Semicolon-separated values'),
    (3, 'console.log("test");', 'JavaScript code');

-- WHERE clause with string containing semicolon
SELECT * FROM test_strings WHERE code LIKE '%SELECT%';

-- String with multiple semicolons
INSERT INTO test_strings VALUES (4, 'a;b;c;d;e;f', 'Many semicolons');

SELECT id, description FROM test_strings;
