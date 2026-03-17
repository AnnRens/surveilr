import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import {
  assertEquals,
  assertExists,
} from "https://deno.land/std@0.187.0/testing/asserts.ts";
import * as path from "https://deno.land/std@0.224.0/path/mod.ts";
import { DB } from "https://deno.land/x/sqlite@v3.9.1/mod.ts";

const E2E_TEST_DIR = path.join(Deno.cwd(), "support/regression-tests");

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

Deno.test("[SURVEILR-REGRESSION-011] set env variables with credentials command", async () => {
  const microsoftClientId = "client_id";
  const microsoftSecret = "secretkey";

  const setCredentialResult =
    await $`surveilr admin credentials microsoft-365 -i ${microsoftClientId} -s ${microsoftSecret} --env`
      .text();
  const expectedOutput =
    `MICROSOFT_365_CLIENT_ID=${microsoftClientId}\nMICROSOFT_365_CLIENT_SECRET=${microsoftSecret}`;
  assertEquals(setCredentialResult, expectedOutput);
});

Deno.test("[SURVEILR-REGRESSION-012]initialize empty rssd", async (t) => {
  const emptyRssdPath = path.join(E2E_TEST_DIR, "empty-e2e-test.sqlite.db");

  await t.step("without device", async () => {
    const initResult = await $`surveilr admin init -d ${emptyRssdPath}`;
    assertEquals(
      initResult.code,
      0,
      `❌ Error: Failed to initialize RSSD: ${emptyRssdPath}`,
    );

    assertExists(
      await Deno.stat(emptyRssdPath).catch(() => null),
      `❌ Error: RSSD: ${emptyRssdPath} was not created`,
    );
  });

  await t.step("with device and remove existing RSSD first", async () => {
    const initResult =
      await $`surveilr admin init -d ${emptyRssdPath} -r --with-device`;
    assertEquals(
      initResult.code,
      0,
      `❌ Error: Failed to initialize RSSD: ${emptyRssdPath}`,
    );

    assertExists(
      await Deno.stat(emptyRssdPath).catch(() => null),
      `❌ Error: RSSD: ${emptyRssdPath} was not created`,
    );

    // Disable WAL mode for testing
    await disableWalMode(emptyRssdPath);

    const db = new DB(emptyRssdPath);
    const device = db.query<[string]>("SELECT state FROM device LIMIT 1");
    const state = device[0][0];

    assertEquals(
      state,
      `"SINGLETON"`,
      `❌ Error: device state in RSSD: ${emptyRssdPath} is not singleton`,
    );
    db.close();

    await cleanupDatabase(emptyRssdPath);
  });
});

Deno.test("[SURVEILR-REGRESSION-013] merge RSSDs", async () => {
  const aggregatedRssdPath = path.join(
    E2E_TEST_DIR,
    "resource-surveillance-aggregated.sqlite.db",
  );

  const mergeResult = await $`surveilr admin merge -d ${aggregatedRssdPath}`;
  assertEquals(
    mergeResult.code,
    0,
    `❌ Error: Failed to merge RSSDs`,
  );

  assertExists(
    await Deno.stat(aggregatedRssdPath).catch(() => null),
    `❌ Error: RSSD: ${aggregatedRssdPath} was not created`,
  );

  try {
    await cleanupDatabase(aggregatedRssdPath);
    console.log(
      `🧹 Successfully cleaned up RSSD file at ${aggregatedRssdPath}`,
    );
  } catch (error) {
    console.error(
      `❌ Failed to delete RSSD file at ${aggregatedRssdPath}:`,
      error,
    );
    throw error;
  }
});
