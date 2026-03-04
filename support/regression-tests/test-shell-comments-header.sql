/* ====================================================================
   Test Case: Large Header Comment with Semicolons
   ====================================================================

   This test validates that large header comments containing semicolons
   do not cause statement splitting errors.

   Common pattern in SQL files: Documentation blocks that reference
   example queries or code snippets containing semicolons.

   Examples mentioned in docs:
   - SELECT * FROM users WHERE active = 1;
   - UPDATE settings SET value = 'new' WHERE key = 'config';
   - These should not trigger statement splits!

   Expected: This entire comment block should be treated as one unit,
   and the CREATE TABLE statement below should execute successfully.
   ====================================================================
*/

CREATE TEMP TABLE test_header_comments (
    id INTEGER,
    description TEXT
);

INSERT INTO test_header_comments VALUES (1, 'Test passed');
