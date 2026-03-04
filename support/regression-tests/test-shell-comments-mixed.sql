/* ====================================================================
   Test Case: Mixed Comment Styles with Complex Patterns
   ====================================================================

   This test combines multiple comment styles and edge cases:
   - Block comments with semicolons
   - Line comments with semicolons
   - String literals with semicolons
   - Nested-looking patterns (properly balanced)

   Example SQL mentioned in comments: SELECT 1; UPDATE x; DELETE y;
   ====================================================================
*/

-- Create table with inline comments
CREATE TEMP TABLE test_mixed /* table; definition */ (
    id INTEGER, -- primary; key
    sql_code TEXT, /* code; column */
    notes TEXT -- notes; field
);

-- Insert with string literals and comments
INSERT INTO test_mixed VALUES
    (1, 'SELECT * FROM t1; JOIN t2;', 'Multi-statement'), -- first; row
    (2, 'UPDATE t SET x=1; WHERE y=2;', 'Update query'); /* second; row */

/* Block comment before query
   Contains: DELETE FROM logs; VACUUM;
   Should not split!
*/
SELECT
    id, -- identifier; field
    sql_code, /* code; content */
    notes -- description; text
FROM test_mixed
WHERE sql_code LIKE '%SELECT%'; -- filter; condition

-- Final comment with semicolons; multiple; here; end;
