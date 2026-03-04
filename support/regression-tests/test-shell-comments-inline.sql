-- Test Case: Inline Block Comments with Semicolons
-- Validates that inline block comments containing semicolons work correctly

CREATE TEMP TABLE test_inline /* This is an inline comment; with semicolon */ (
    id INTEGER /* another inline; comment */,
    status TEXT /* status field; important */
);

INSERT INTO test_inline VALUES
    (1, 'active') /* insert; with comment */,
    (2, 'pending'); /* second row; done */

-- Comment: Query would go here but removed for rusqlite compatibility
