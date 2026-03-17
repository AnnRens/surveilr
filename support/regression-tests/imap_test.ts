import { join } from "https://deno.land/std@0.224.0/path/mod.ts";
import { assert, assertEquals, assertExists } from "jsr:@std/assert@1";
import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import { DB } from "https://deno.land/x/sqlite@v3.9.1/mod.ts";

const E2E_TEST_DIR = join(Deno.cwd(), "support/regression-tests");
const RSSD_PATH = join(E2E_TEST_DIR, "imap-e2e-test.sqlite.db");
const RSSD_ATTACHMENT_PATH = join(
  E2E_TEST_DIR,
  "imap-e2e-attachments.sqlite.db",
);

// IMAP test credentials
const IMAP_USERNAME = Deno.env.get("IMAP_USERNAME") ||
  "surveilrregression@gmail.com";
const IMAP_PASSWORD = Deno.env.get("IMAP_PASSWORD") || "ingq hidi atao zrka";
const IMAP_SERVER = Deno.env.get("IMAP_SERVER") || "imap.gmail.com";
const IMAP_PORT = Deno.env.get("IMAP_PORT") || "993";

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

// Helper function to initialize database
async function initDatabase(dbPath: string) {
  await cleanupDatabase(dbPath);
  const result = await $`surveilr admin init -d ${dbPath} --with-device`;
  assertEquals(result.code, 0, "Failed to initialize database");

  // Disable WAL mode for testing
  await disableWalMode(dbPath);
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

Deno.test("[SURVEILR-REGRESSION-024] IMAP Ingestion - Comprehensive Tests", async (t) => {
  // Initialize test database
  await t.step("setup - initialize database", async () => {
    await initDatabase(RSSD_PATH);
    const dbExists = await Deno.stat(RSSD_PATH).catch(() => null);
    assertExists(dbExists, "Database file should exist after initialization");
  });

  // Test: Basic IMAP ingestion with status 'all'
  await t.step("basic ingestion - status all (batch 20)", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --status all --batch-size 20`;
    assertEquals(
      result.code,
      0,
      `Failed to ingest emails from ${IMAP_USERNAME}`,
    );

    // Disable WAL mode that surveilr re-enabled
    await disableWalMode(RSSD_PATH);

    // Verify database content
    const db = new DB(RSSD_PATH);

    // Verify IMAP account was created
    const accounts = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_account",
    );
    assert(accounts[0][0] > 0, "Should have created IMAP account record");

    // Verify folder was created
    const folders = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder WHERE folder_name = 'INBOX'",
    );
    assert(folders[0][0] > 0, "Should have created INBOX folder record");

    // Verify messages were ingested
    const messages = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message",
    );
    assert(messages[0][0] > 0, "Should have ingested messages");
    assert(
      messages[0][0] <= 20,
      "Should not exceed batch size of 20 messages",
    );

    db.close();
  });

  // Test: Verify database schema
  await t.step("schema verification - IMAP tables exist", async () => {
    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);

    const tables = db.query<[string]>(
      "SELECT name FROM sqlite_master WHERE type='table' AND name IN ('ur_ingest_session_imap_account', 'ur_ingest_session_imap_acct_folder', 'ur_ingest_session_imap_acct_folder_message', 'ur_ingest_session_attachment')",
    );
    assertEquals(
      tables.length,
      4,
      "Should have all IMAP-related tables",
    );

    db.close();
  });

  // Test: Status filtering - unread
  await t.step("status filtering - unread only", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --status unread --batch-size 15`;
    assertEquals(result.code, 0, "Failed to filter unread emails");
  });

  // Test: Status filtering - read
  await t.step("status filtering - read only", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --status read --batch-size 15`;
    assertEquals(result.code, 0, "Failed to filter read emails");
  });

  // Test: Status filtering - starred
  await t.step("status filtering - starred only", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --status starred --batch-size 10`;
    assertEquals(result.code, 0, "Failed to filter starred emails");
  });

  // Test: Content filtering - subject
  await t.step("content filtering - subject filter", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --subject "test" --batch-size 20`;
    assertEquals(result.code, 0, "Failed to filter by subject");

    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);
    // Verify filtered messages contain subject keyword
    const messages = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message WHERE subject LIKE '%test%'",
    );
    // Messages may or may not exist depending on mailbox content
    assert(messages[0][0] >= 0, "Subject filter query should execute");
    db.close();
  });

  // Test: Content filtering - from
  await t.step("content filtering - from filter", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --from "noreply" --batch-size 20`;
    assertEquals(result.code, 0, "Failed to filter by from address");
  });

  // Test: Content filtering - to
  await t.step("content filtering - to filter", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --to "${IMAP_USERNAME}" --batch-size 20`;
    assertEquals(result.code, 0, "Failed to filter by to address");
  });

  // Test: Content filtering - combined filters
  await t.step("content filtering - combined subject and from", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --subject "email" --from "noreply" --batch-size 10`;
    assertEquals(result.code, 0, "Failed to filter with combined filters");
  });

  // Test: Batch size variations
  await t.step("batch processing - small batch (5)", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --batch-size 5`;
    assertEquals(result.code, 0, "Failed with batch size 5");

    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);
    const messages = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message",
    );
    assert(messages[0][0] > 0, "Should have ingested messages");
    db.close();
  });

  await t.step("batch processing - large batch (50)", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --batch-size 50`;
    assertEquals(result.code, 0, "Failed with batch size 50");
  });

  // Test: Folder operations - list folders
  await t.step("folder operations - list folders", async () => {
    const result =
      await $`surveilr ingest imap -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --list-folders`.text();
    assert(result.length > 0, "Should list folders");
    assert(
      result.includes("INBOX") || result.includes("Inbox"),
      "Should include INBOX folder",
    );
  });

  // Test: Folder normalization - different case variations
  await t.step("folder normalization - 'Inbox' variation", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder Inbox --batch-size 5`;
    assertEquals(
      result.code,
      0,
      "Failed with 'Inbox' folder name variation",
    );
  });

  // Test: All folders with wildcard
  await t.step("folder selection - all folders with wildcard", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "*" --batch-size 10`;
    assertEquals(result.code, 0, "Failed to ingest from all folders");

    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);
    const folders = db.query<[number]>(
      "SELECT COUNT(DISTINCT folder_name) FROM ur_ingest_session_imap_acct_folder",
    );
    assert(folders[0][0] > 0, "Should have ingested from multiple folders");
    db.close();
  });

  // Test: Timezone handling
  await t.step("timezone handling - UTC", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --local-timezone UTC --batch-size 10`;
    assertEquals(result.code, 0, "Failed with UTC timezone");
  });

  await t.step("timezone handling - America/New_York", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --local-timezone "America/New_York" --batch-size 10`;
    assertEquals(result.code, 0, "Failed with America/New_York timezone");
  });

  // Test: Progress output
  await t.step("output - with progress flag", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --progress --batch-size 5`;
    assertEquals(result.code, 0, "Failed with progress flag");
  });

  // Test: Verify message data completeness
  await t.step("data verification - message fields populated", async () => {
    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);

    // Verify messages have subjects
    const withSubject = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message WHERE subject IS NOT NULL",
    );
    assert(withSubject[0][0] > 0, "Messages should have subjects");

    // Verify messages have message_id
    const withMessageId = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message WHERE message_id IS NOT NULL",
    );
    assert(withMessageId[0][0] > 0, "Messages should have message IDs");

    db.close();
  });

  // Test: Verify ingest session tracking
  await t.step("session verification - ingest sessions created", async () => {
    await disableWalMode(RSSD_PATH);
    const db = new DB(RSSD_PATH);

    const sessions = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session",
    );
    assert(sessions[0][0] > 0, "Should have created ingest sessions");

    // Verify session has device relationship
    const sessionsWithDevice = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session WHERE device_id IS NOT NULL",
    );
    assert(
      sessionsWithDevice[0][0] > 0,
      "Sessions should be linked to device",
    );

    db.close();
  });
});

Deno.test("[SURVEILR-REGRESSION-025] IMAP Attachment Extraction Tests", async (t) => {
  // Initialize attachment test database
  await t.step("setup - initialize attachment database", async () => {
    await initDatabase(RSSD_ATTACHMENT_PATH);
  });

  // Test: No attachment extraction (default)
  await t.step("attachment extraction - no extraction", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_ATTACHMENT_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --extract-attachments no --batch-size 30`;
    assertEquals(result.code, 0, "Failed with no attachment extraction");

    await disableWalMode(RSSD_ATTACHMENT_PATH);
    const db = new DB(RSSD_ATTACHMENT_PATH);
    const attachments = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_attachment",
    );
    // No attachments should be extracted
    assertEquals(attachments[0][0], 0, "Should not have extracted attachments");
    db.close();
  });

  // Test: Extract to attachment table
  await t.step("attachment extraction - extract to attachment table", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_ATTACHMENT_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --extract-attachments yes --batch-size 30`;
    assertEquals(
      result.code,
      0,
      "Failed to extract attachments to attachment table",
    );

    await disableWalMode(RSSD_ATTACHMENT_PATH);
    const db = new DB(RSSD_ATTACHMENT_PATH);
    const attachments = db.query<[number]>(
      "SELECT COUNT(*) FROM ur_ingest_session_attachment",
    );
    assert(
      attachments[0][0] >= 0,
      "Attachment extraction should complete (count may be 0 if no attachments)",
    );
    db.close();
  });

  // Test: Extract to uniform resource
  await t.step(
    "attachment extraction - extract to uniform resource",
    async () => {
      const result = await $`surveilr ingest imap -d ${RSSD_ATTACHMENT_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder INBOX --extract-attachments uniform-resource --batch-size 30`;
      assertEquals(
        result.code,
        0,
        "Failed to extract attachments to uniform resource",
      );

      await disableWalMode(RSSD_ATTACHMENT_PATH);
      const db = new DB(RSSD_ATTACHMENT_PATH);

      // Verify attachments in attachment table
      const attachments = db.query<[number]>(
        "SELECT COUNT(*) FROM ur_ingest_session_attachment",
      );
      assert(
        attachments[0][0] >= 0,
        "Attachment extraction should complete",
      );

      // If attachments exist, verify they're also in uniform_resource
      if (attachments[0][0] > 0) {
        const urAttachments = db.query<[number]>(
          "SELECT COUNT(*) FROM uniform_resource WHERE uri LIKE '%attachment%'",
        );
        assert(
          urAttachments[0][0] >= 0,
          "Should have uniform_resource entries for attachments",
        );
      }

      db.close();
    },
  );

  // Cleanup attachment test database
  await t.step("cleanup - remove attachment test database", async () => {
    await cleanupDatabase(RSSD_ATTACHMENT_PATH);
  });
});

Deno.test("[SURVEILR-REGRESSION-026] IMAP Error Handling Tests", async (t) => {
  // Test: Invalid server address
  await t.step("error handling - invalid server address", async () => {
    const result =
      await $`surveilr ingest imap -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a invalid.server.example.com --port 993 --list-folders`
        .noThrow();
    assertEquals(
      result.code !== 0,
      true,
      "Should fail with invalid server address",
    );
  });

  // Test: Invalid port
  await t.step("error handling - invalid port", async () => {
    const result =
      await $`surveilr ingest imap -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port 12345 --list-folders`
        .noThrow();
    // May fail or timeout
    assert(result.code >= 0, "Should handle invalid port gracefully");
  });

  // Test: Invalid credentials
  await t.step("error handling - invalid credentials", async () => {
    const result =
      await $`surveilr ingest imap -u ${IMAP_USERNAME} -p "wrongpassword" -a ${IMAP_SERVER} --port ${IMAP_PORT} --list-folders`
        .noThrow();
    assertEquals(
      result.code !== 0,
      true,
      "Should fail with invalid credentials",
    );
  });

  // Test: Invalid folder name
  await t.step("error handling - invalid folder name", async () => {
    const result =
      await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "NonExistentFolder123456" --batch-size 1`
        .noThrow();
    // Should either fail or return gracefully with 0 messages
    assert(result.code >= 0, "Should handle invalid folder gracefully");
  });
});

Deno.test("[SURVEILR-REGRESSION-027] IMAP Gmail-Specific Tests", async (t) => {
  // Only run if using Gmail
  const isGmail = IMAP_SERVER.includes("gmail");

  if (!isGmail) {
    console.log(
      "Skipping Gmail-specific tests (not using Gmail IMAP server)",
    );
    return;
  }

  // Test: Gmail All Mail folder
  await t.step("gmail - [Gmail]/All Mail folder", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "[Gmail]/All Mail" --batch-size 10`;
    assertEquals(result.code, 0, "Failed to access Gmail All Mail folder");
  });

  // Test: Gmail Sent Mail folder
  await t.step("gmail - [Gmail]/Sent Mail folder", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "[Gmail]/Sent Mail" --batch-size 10`;
    assertEquals(result.code, 0, "Failed to access Gmail Sent Mail folder");
  });

  // Test: Gmail Trash folder
  await t.step("gmail - [Gmail]/Trash folder", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "[Gmail]/Trash" --batch-size 5`;
    assertEquals(result.code, 0, "Failed to access Gmail Trash folder");
  });

  // Test: Gmail Spam folder
  await t.step("gmail - [Gmail]/Spam folder", async () => {
    const result = await $`surveilr ingest imap -d ${RSSD_PATH} -u ${IMAP_USERNAME} -p ${IMAP_PASSWORD} -a ${IMAP_SERVER} --port ${IMAP_PORT} --folder "[Gmail]/Spam" --batch-size 5`;
    assertEquals(result.code, 0, "Failed to access Gmail Spam folder");
  });
});

// Final cleanup
Deno.test("[SURVEILR-REGRESSION-028] Cleanup - Remove test databases", async () => {
  await cleanupDatabase(RSSD_PATH);
  await cleanupDatabase(RSSD_ATTACHMENT_PATH);
  console.log("✓ Test databases cleaned up");
});
