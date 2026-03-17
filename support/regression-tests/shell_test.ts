import { assert, assertEquals, assertExists } from "jsr:@std/assert@1";
import * as path from "https://deno.land/std@0.224.0/path/mod.ts";
import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import { DB } from "https://deno.land/x/sqlite@v3.9.1/mod.ts";

const E2E_TEST_DIR = path.join(Deno.cwd(), "support/regression-tests");
const TEST_RSSD_PATH = path.join(E2E_TEST_DIR, "shell-test.sqlite.db");
const TEST_SQL_FILE = path.join(E2E_TEST_DIR, "test-shell.sql");
const TEST_OUTPUT_JSON = path.join(E2E_TEST_DIR, "shell-output.json");

// Helper function to clean up test databases
// Handles WAL mode auxiliary files created since surveilr v3.30.0
async function cleanupDatabase(dbPath: string) {
  // Remove main database file
  if (await Deno.stat(dbPath).catch(() => null)) {
    await Deno.remove(dbPath).catch(() => false);
  }

  // Remove WAL mode auxiliary files (added in surveilr v3.30.0)
  // WAL mode creates .db-wal and .db-shm files that must be cleaned up
  const walPath = `${dbPath}-wal`;
  const shmPath = `${dbPath}-shm`;

  if (await Deno.stat(walPath).catch(() => null)) {
    await Deno.remove(walPath).catch(() => false);
  }

  if (await Deno.stat(shmPath).catch(() => null)) {
    await Deno.remove(shmPath).catch(() => false);
  }
}

// Helper function to disable WAL mode and checkpoint any existing WAL data
// surveilr v3.30.0+ re-enables WAL mode on every database open, so we need to
// disable it after each surveilr command when using mixed SQLite clients
async function disableWalMode(dbPath: string) {
  try {
    // First checkpoint any WAL data into the main database
    await $`sqlite3 ${dbPath} "PRAGMA wal_checkpoint(TRUNCATE);"`;
  } catch {
    // WAL file may not exist, which is fine
  }

  // Then switch to DELETE mode (rollback journal)
  await $`sqlite3 ${dbPath} "PRAGMA journal_mode=DELETE;"`;
}

Deno.test("[SURVEILR-REGRESSION-022]shell command - comprehensive tests", async (t) => {
  await t.step("setup - initialize test database", async () => {
    await cleanupDatabase(TEST_RSSD_PATH);
    await $`surveilr admin init -d ${TEST_RSSD_PATH} --with-device`;

    // Ingest some test data
    const testFixturesDir = path.join(Deno.cwd(), "support/test-fixtures");
    await $`surveilr ingest files -d ${TEST_RSSD_PATH} -r ${testFixturesDir}`;

    // Keep WAL mode enabled for shell tests (especially DuckDB)
  });

  await t.step("create test SQL file", async () => {
    const sqlContent = `SELECT COUNT(*) as total FROM uniform_resource;
SELECT name FROM device;`;

    await Deno.writeTextFile(TEST_SQL_FILE, sqlContent);

    assertExists(
      await Deno.stat(TEST_SQL_FILE).catch(() => null),
      "Test SQL file should be created",
    );
  });

  await t.step("execute SQL file - default output", async () => {
    const result = await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE}`;
    assertEquals(result.code, 0, "Shell command should execute successfully");
  });

  await t.step("execute SQL file - JSON output", async () => {
    const result =
      await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE} --output json`.text();
    assertEquals(result.length > 0, true, "JSON output should be produced");

    // Multiple queries produce multiple JSON outputs (one per query)
    // Just verify the output contains JSON-like content
    assert(result.includes("[") || result.includes("{"), "Should contain JSON structure");
  });

  await t.step("execute SQL file - table output", async () => {
    const result =
      await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE} --output table`.text();
    assert(result.length > 0, "Table output should be produced");
  });

  await t.step("execute SQL file - no observability", async () => {
    const result =
      await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE} --no-observability`;
    assertEquals(
      result.code,
      0,
      "Shell with no observability should succeed",
    );
  });

  await t.step("execute SQL file - DuckDB engine", async () => {
    const result =
      await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB engine should execute successfully");
  });

  await t.step("execute SQL file - DuckDB with no observability", async () => {
    const result =
      await $`surveilr shell -d ${TEST_RSSD_PATH} ${TEST_SQL_FILE} --engine duckdb --no-observability`;
    assertEquals(
      result.code,
      0,
      "DuckDB with no observability should succeed",
    );
  });

  await t.step("execute SQL via stdin", async () => {
    const sqlQuery = "SELECT COUNT(*) FROM uniform_resource;";
    const result =
      await $`echo ${sqlQuery} | surveilr shell -d ${TEST_RSSD_PATH}`;
    assertEquals(result.code, 0, "Shell via stdin should execute successfully");
  });

  await t.step("verify shell execution results", async () => {
    // Disable WAL mode temporarily to verify with Deno SQLite
    try {
      await $`sqlite3 ${TEST_RSSD_PATH} "PRAGMA wal_checkpoint(TRUNCATE);"`;
    } catch {
      // WAL file may not exist
    }
    await $`sqlite3 ${TEST_RSSD_PATH} "PRAGMA journal_mode=DELETE;"`;

    const db = new DB(TEST_RSSD_PATH);

    // Verify database is accessible
    const result = db.query<[number]>("SELECT COUNT(*) FROM uniform_resource");
    assert(result[0][0] >= 0, "Should be able to query the database");

    db.close();
  });

  await t.step("cleanup - remove test files", async () => {
    await cleanupDatabase(TEST_RSSD_PATH);

    if (await Deno.stat(TEST_SQL_FILE).catch(() => null)) {
      await Deno.remove(TEST_SQL_FILE);
    }

    if (await Deno.stat(TEST_OUTPUT_JSON).catch(() => null)) {
      await Deno.remove(TEST_OUTPUT_JSON);
    }
  });
});

Deno.test("[SURVEILR-REGRESSION-023]shell command - SQL comment parsing tests", async (t) => {
  const testDbPath = path.join(E2E_TEST_DIR, "shell-comments-test.sqlite.db");

  await t.step("setup - initialize test database", async () => {
    await cleanupDatabase(testDbPath);
    await $`surveilr admin init -d ${testDbPath} --with-device`;
  });

  await t.step("DuckDB - large header comment with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-header.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB should handle large header comments with semicolons");
  });

  await t.step("DuckDB - inline block comments with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-inline.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB should handle inline block comments with semicolons");
  });

  await t.step("DuckDB - line comments with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-line.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB should handle line comments with semicolons");
  });

  await t.step("DuckDB - string literals with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-strings.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB should handle string literals with semicolons");
  });

  await t.step("DuckDB - mixed comment styles", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-mixed.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile} --engine duckdb`;
    assertEquals(result.code, 0, "DuckDB should handle mixed comment styles with semicolons");
  });

  await t.step("Rusqlite - large header comment with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-header.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile}`;
    assertEquals(result.code, 0, "Rusqlite should handle large header comments with semicolons");
  });

  await t.step("Rusqlite - inline block comments with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-inline.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile}`;
    assertEquals(result.code, 0, "Rusqlite should handle inline block comments with semicolons");
  });

  await t.step("Rusqlite - line comments with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-comments-line.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile}`;
    assertEquals(result.code, 0, "Rusqlite should handle line comments with semicolons");
  });

  await t.step("Rusqlite - string literals with semicolons", async () => {
    const testFile = path.join(E2E_TEST_DIR, "test-shell-strings.sql");
    const result = await $`surveilr shell -d ${testDbPath} ${testFile}`;
    assertEquals(result.code, 0, "Rusqlite should handle string literals with semicolons");
  });

  await t.step("cleanup - remove test database", async () => {
    await cleanupDatabase(testDbPath);
  });
});