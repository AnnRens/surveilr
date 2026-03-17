import { join } from "https://deno.land/std@0.224.0/path/mod.ts";
import {
  assert,
  assertEquals,
  assertExists,
  assertNotEquals,
} from "jsr:@std/assert@1";
import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import { DB } from "https://deno.land/x/sqlite@v3.9.1/mod.ts";

const E2E_TEST_DIR = join(Deno.cwd(), "support/regression-tests");
const TEST_FIXTURES_DIR = join(Deno.cwd(), "support/test-fixtures");
const RSSD_PATH = join(
  E2E_TEST_DIR,
  "orchestration-e2e-test.sqlite.db",
);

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


Deno.test("[SURVEILR-REGRESSION-021] orchestration and transformations", async (t) => {
  await t.step("setup - initialize test database and ingest test fixtures", async () => {
    await cleanupDatabase(RSSD_PATH);

    // Ingest test fixture files
    const ingestResult =
      await $`surveilr ingest files -d ${RSSD_PATH} -r ${TEST_FIXTURES_DIR}`;
    assertEquals(
      ingestResult.code,
      0,
      `❌ Error: Failed to ingest test fixtures`,
    );

    // Disable WAL mode before opening with Deno SQLite module
    await disableWalMode(RSSD_PATH);
  });

  await t.step("transform HTML - with CSS selector", async () => {
    // HTML file already ingested in setup step
    // Transform HTML with CSS selector
    const transformResult =
      await $`surveilr orchestrate -d ${RSSD_PATH} transform-html -c "all-paragraphs:p" -f json`;
    assertEquals(
      transformResult.code,
      0,
      "HTML transformation should succeed",
    );

    // Disable WAL mode before opening DB
    await disableWalMode(RSSD_PATH);

    // Verify transformation was stored
    const db = new DB(RSSD_PATH);
    const transforms = db.query<[number]>(
      "SELECT COUNT(*) FROM uniform_resource_transform WHERE content IS NOT NULL",
    );
    assert(
      transforms[0][0] > 0,
      "HTML transformations should be stored in uniform_resource_transform",
    );
    db.close();
  });

  await t.step("transform XML - verify auto-transform", async () => {
    // XML files already ingested in setup step
    // XML is automatically transformed to JSON during ingestion
    const db = new DB(RSSD_PATH);

    // Verify XML was auto-transformed
    const xmlResources = db.query<[number]>(
      "SELECT COUNT(*) FROM uniform_resource WHERE nature='xml'",
    );
    assert(
      xmlResources[0][0] > 0,
      "XML files should be stored with correct nature",
    );

    // Verify auto-transform to JSON
    const autoTransforms = db.query<[number]>(
      "SELECT COUNT(*) FROM uniform_resource_transform WHERE content IS NOT NULL",
    );
    assert(
      autoTransforms[0][0] > 0,
      "XML should be auto-transformed to JSON in uniform_resource_transform",
    );

    db.close();
  });
});
