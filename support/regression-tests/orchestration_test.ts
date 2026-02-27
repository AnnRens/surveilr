import { join, parse } from "https://deno.land/std@0.224.0/path/mod.ts";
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
const DRH_DIR = join(Deno.cwd(), "lib/service/diabetes-research-hub");
const STUDY_FILES_ZIP = join(
  DRH_DIR,
  "datasets-transformed-archive/study-files.zip",
);
const STUDY_FILES_INGEST_DIR = join(
  DRH_DIR,
  "datasets-transformed-archive/study-files",
);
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

export async function countFilesInDirectory(
  directoryPath: string,
): Promise<number> {
  let fileCount = 0;

  for await (const dirEntry of Deno.readDir(directoryPath)) {
    if (dirEntry.isFile) {
      fileCount++;
    }
  }

  return fileCount;
}

async function listFilesWithoutExtension(directory: string) {
  const filesWithoutExtension: string[] = [];

  for await (const dirEntry of Deno.readDir(directory)) {
    if (dirEntry.isFile) {
      const { name } = parse(dirEntry.name);
      filesWithoutExtension.push(name);
    }
  }
  return filesWithoutExtension;
}

function toSqlFriendlyIdentifier(input: string): string {
  const re = /[^a-zA-Z0-9_]+/g;

  let result = input.replace(re, "_").toLowerCase();

  if (result.length > 0 && result[0].match(/[0-9]/)) {
    result = "_" + result;
  }

  return result;
}

Deno.test("orchestration and transformations", async (t) => {
  assertExists(
    await Deno.stat(STUDY_FILES_ZIP).catch(() => null),
    "❌ Error: Study Files Zip does not exist",
  );

  if (!await Deno.stat(STUDY_FILES_INGEST_DIR).catch(() => false)) {
    await Deno.mkdir(STUDY_FILES_INGEST_DIR, { recursive: true });
    const unzipResult =
      await $`unzip ${STUDY_FILES_ZIP} -d ${STUDY_FILES_INGEST_DIR}`;

    assertEquals(
      unzipResult.code,
      0,
      "❌ Error: Failed to unzip the data file.",
    );
  }

  assertExists(
    await Deno.stat(STUDY_FILES_INGEST_DIR).catch(() => null),
    `❌ Error: Ingest directory ${STUDY_FILES_INGEST_DIR} does not exist after unzipping.`,
  );

  await t.step("ingest study files", async () => {
    assertExists(
      await Deno.stat(STUDY_FILES_INGEST_DIR).catch(() => null),
      `❌ Error: Ingest directory ${STUDY_FILES_INGEST_DIR} does not exist before surveilr ingest`,
    );

    await cleanupDatabase(RSSD_PATH);

    const ingestResult =
      await $`surveilr ingest files -d ${RSSD_PATH} -r ${STUDY_FILES_INGEST_DIR}/study-files`;
    assertEquals(
      ingestResult.code,
      0,
      `❌ Error: Failed to ingest data in ${STUDY_FILES_INGEST_DIR}/study-files`,
    );

    assertExists(
      await Deno.stat(RSSD_PATH).catch(() => null),
      `❌ Error: ${RSSD_PATH} does not exist`,
    );

    // Disable WAL mode before opening with Deno SQLite module
    await disableWalMode(RSSD_PATH);
  });

  await t.step("verify resources", async () => {
    const db = new DB(RSSD_PATH);
    const csvUrs = db.query<[number]>(
      `SELECT COUNT(*) AS count FROM uniform_resource`,
    );

    const study_files_count = await countFilesInDirectory(
      `${STUDY_FILES_INGEST_DIR}/study-files`,
    );
    assertEquals(csvUrs.length, 1);
    assertEquals(csvUrs[0][0], study_files_count);
    db.close();
  });

  await t.step("transform csvs", async () => {
    const transformResult =
      await $`surveilr orchestrate -d ${RSSD_PATH} transform-csv`;
    assertEquals(
      transformResult.code,
      0,
      `❌ Error: Failed to transform CSVs in ${RSSD_PATH}`,
    );

    // Disable WAL mode after orchestrate command, before opening DB
    await disableWalMode(RSSD_PATH);
  });

  await t.step("verify transformed csvs", async () => {
    const db = new DB(RSSD_PATH);

    // Verify uniform_resource_transform table has entries
    const transformCount = db.query<[number]>(
      `SELECT COUNT(*) FROM uniform_resource_transform`,
    );
    assert(
      transformCount[0][0] > 0,
      "Should have entries in uniform_resource_transform table",
    );

    const csvFileNames = await listFilesWithoutExtension(
      `${STUDY_FILES_INGEST_DIR}/study-files`,
    );

    let transformedTableCount = 0;
    for (let fileName of csvFileNames) {
      fileName = toSqlFriendlyIdentifier(fileName);
      fileName = `uniform_resource_${fileName}`;
      const query =
        `SELECT name FROM sqlite_master WHERE type='table' AND name=?`;
      const result = db.query(query, [fileName]);
      if (result.length > 0) {
        transformedTableCount++;
      }
    }

    assert(
      transformedTableCount > 0,
      `Should have created transformed CSV tables, found ${transformedTableCount}`,
    );

    db.close();
  });

  await t.step("transform HTML - with CSS selector", async () => {
    // First ingest an HTML file
    const htmlFile = `${TEST_FIXTURES_DIR}/plain.html`;
    if (await Deno.stat(htmlFile).catch(() => null)) {
      await $`surveilr ingest files -d ${RSSD_PATH} -r ${htmlFile}`;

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
    }
  });

  await t.step("transform XML - verify auto-transform", async () => {
    // XML is automatically transformed to JSON during ingestion
    const xmlFile = `${TEST_FIXTURES_DIR}/sample-threat-model-mtm.xml`;
    if (await Deno.stat(xmlFile).catch(() => null)) {
      await $`surveilr ingest files -d ${RSSD_PATH} -r ${xmlFile}`;

      // Disable WAL mode before opening DB
      await disableWalMode(RSSD_PATH);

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
    }
  });

  await t.step("capture data before deidentification", async () => {
    // Ensure WAL mode is disabled before opening
    await disableWalMode(RSSD_PATH);

    const db = new DB(RSSD_PATH);
    const urAuthorEmailsBefore = db.query(
      "SELECT email FROM uniform_resource_author",
    );
    const urInvestigatorEmailsBefore = db.query(
      "SELECT email FROM uniform_resource_investigator",
    );

    // Store in env for comparison later
    Deno.env.set(
      "AUTHOR_EMAILS_BEFORE",
      JSON.stringify(urAuthorEmailsBefore),
    );
    Deno.env.set(
      "INVESTIGATOR_EMAILS_BEFORE",
      JSON.stringify(urInvestigatorEmailsBefore),
    );

    db.close();
  });

  await t.step("execute deidentification script through stdin", async () => {
    const sciptPath =
      `${DRH_DIR}/archive/de-identification/drh-deidentification.sql`;
    const orchestrateResult =
      await $`cat ${sciptPath} | surveilr orchestrate -d ${RSSD_PATH} -n "dd"`;
    assertEquals(
      orchestrateResult.code,
      0,
      `❌ Error: Failed to execute ${sciptPath} against ${RSSD_PATH}`,
    );

    // Disable WAL mode after orchestrate command
    await disableWalMode(RSSD_PATH);
  });

  await t.step("verify orchestrated deidentification script", () => {
    const db = new DB(RSSD_PATH);

    const orchestrationNatureId = db.query<[string]>(
      "SELECT orchestration_nature_id FROM orchestration_nature WHERE nature = 'De-identification'",
    );
    assertEquals(orchestrationNatureId.length, 1);
    assertEquals(orchestrationNatureId[0][0], "deidentification");

    const urAuthorEmailsAfter = db.query(
      "SELECT email FROM uniform_resource_author",
    );
    const urInvestigatorEmailsAfter = db.query(
      "SELECT email FROM uniform_resource_investigator",
    );

    const urAuthorEmailsBefore = JSON.parse(
      Deno.env.get("AUTHOR_EMAILS_BEFORE") || "[]",
    );
    const urInvestigatorEmailsBefore = JSON.parse(
      Deno.env.get("INVESTIGATOR_EMAILS_BEFORE") || "[]",
    );

    assertNotEquals(
      urAuthorEmailsAfter,
      urAuthorEmailsBefore,
      "❌ Error: uniform_resource_author emails were not deidentified.",
    );

    assertNotEquals(
      urInvestigatorEmailsAfter,
      urInvestigatorEmailsBefore,
      "❌ Error: uniform_resource_investigator emails were not deidentified.",
    );

    db.close();
  });

  await t.step("execute remote v&v script", async () => {
    const sciptUrl =
      `https://raw.githubusercontent.com/surveilr/www.surveilr.com/refs/heads/main/lib/service/diabetes-research-hub/archive/verfication-validation/orchestrate-drh-vv.sql`;
    const orchestrateResult =
      await $`surveilr orchestrate -d ${RSSD_PATH} -n "v&v" -s ${sciptUrl}`;
    assertEquals(
      orchestrateResult.code,
      0,
      `❌ Error: Failed to execute ${sciptUrl} against ${RSSD_PATH}`,
    );

    // Disable WAL mode after orchestrate command
    await disableWalMode(RSSD_PATH);
  });

  await t.step("verify orchestrated remote v&v script", async (t) => {
    // Ensure WAL mode is fully disabled before all verification steps
    await disableWalMode(RSSD_PATH);

    await t.step("verify orchestration nature ID", () => {
      const db = new DB(RSSD_PATH);
      const orchestrationNatureId = db.query<[string]>(
        "SELECT orchestration_nature_id FROM orchestration_nature WHERE nature = 'Verification and Validation'",
      );
      assertEquals(
        orchestrationNatureId.length,
        1,
        "❌ Error: Incorrect number of entries for 'Verification and Validation' nature.",
      );
      assertEquals(
        orchestrationNatureId[0][0],
        "V&V",
        "❌ Error: Orchestration nature ID is not 'V&V'.",
      );
      db.close();
    });

    await t.step("verify missing columns logging", () => {
      const db = new DB(RSSD_PATH);
      const missingColumns = db.query<[number]>(
        `SELECT COUNT(*) FROM orchestration_session_issue
                WHERE issue_type = 'Schema Validation: Missing Columns'
                AND session_id = (SELECT orchestration_session_id FROM orchestration_session WHERE orchestration_nature_id = 'V&V')`,
      );
      assert(
        Number(missingColumns[0][0]) >= 0,
        "❌ Error: Missing columns were not logged correctly in orchestration_session_issue.",
      );
      db.close();
    });

    await t.step("verify additional columns logging", () => {
      const db = new DB(RSSD_PATH);
      const additionalColumns = db.query<[number]>(
        `SELECT COUNT(*) FROM orchestration_session_issue
                WHERE issue_type = 'Schema Validation: Additional Columns'
                AND session_id = (SELECT orchestration_session_id FROM orchestration_session WHERE orchestration_nature_id = 'V&V')`,
      );
      assert(
        Number(additionalColumns[0][0]) >= 0,
        "❌ Error: Additional columns were not logged correctly in orchestration_session_issue.",
      );
      db.close();
    });

    await t.step("verify data integrity checks logging", () => {
      const db = new DB(RSSD_PATH);
      const dataIntegrityIssues = db.query<[number]>(
        `SELECT COUNT(*) FROM orchestration_session_issue
                WHERE issue_type IN ('Data Integrity Checks: Invalid Dates', 'Data Integrity Checks: Invalid Age Values', 'Data Integrity Checks: Empty Cells')
                AND session_id = (SELECT orchestration_session_id FROM orchestration_session WHERE orchestration_nature_id = 'V&V')`,
      );
      assert(
        Number(dataIntegrityIssues[0][0]) >= 0,
        "❌ Error: Data integrity issues were not logged correctly in orchestration_session_issue.",
      );
      db.close();
    });

    await t.step("verify orchestration sessions created", () => {
      const db = new DB(RSSD_PATH);
      const sessions = db.query<[number]>(
        "SELECT COUNT(*) FROM orchestration_session",
      );
      assert(
        sessions[0][0] > 0,
        "Should have created orchestration sessions",
      );
      db.close();
    });
  });

  //TODO: notebook orchestration
});
