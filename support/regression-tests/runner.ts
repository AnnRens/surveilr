const SUITE_NAME = "surveilr Regression Test Suite";
const TAP_FILE =
  "support/qualityfolio/test-artifacts/results/surveilr-integrated-regression.tap";

// Test files defined at the top using import.meta.url for context
const TEST_FILES = [
  "./functions_test.ts",
  "./webui_test.ts",
  "./admin_test.ts",
  "./doctor_test.ts",
  "./ingest_test.ts",
  "./orchestration_test.ts",
  "./shell_test.ts",
  "./imap_test.ts",
].map((f) => new URL(f, import.meta.url).href);

/**
 * Returns date in MM-DD-YYYY format
 */
function getDate(): string {
  const now = new Date();
  const mm = String(now.getMonth() + 1).padStart(2, "0");
  const dd = String(now.getDate()).padStart(2, "0");
  const yyyy = String(now.getFullYear());
  return `${mm}-${dd}-${yyyy}`;
}

function getTime(): string {
  return new Date().toLocaleTimeString("en-IN", { timeZoneName: "short" });
}

function stripAnsi(text: string): string {
  return text.replace(/\x1B\[[0-9;]*m/g, "");
}

async function getSurveilrVersion(): Promise<string> {
  try {
    const cmd = new Deno.Command("surveilr", {
      args: ["--version"],
      stdout: "piped",
    });
    const { stdout } = await cmd.output();
    const versionOutput = new TextDecoder().decode(stdout).trim();
    return versionOutput.replace(/^surveilr\s+/i, "");
  } catch (_error) {
    return "Unknown Version";
  }
}

/**
 * Runs the child deno test process, streams live output, writes the TAP
 * artifact, prints the summary box, and returns the parsed result lines so
 * the Deno.test wrapper can create individual steps from them.
 */
async function runTests(): Promise<{ name: string; passed: boolean }[]> {
  const surveilrVersion = await getSurveilrVersion();
  console.log(`\n🚀 Starting Suite: ${SUITE_NAME}`);
  console.log(`📅 Date: ${getDate()} | 🕒 Time: ${getTime()}`);
  console.log(`🛠️  surveilr Version: ${surveilrVersion}\n`);

  const header = `TAP version 14
# Suite: ${SUITE_NAME}
# Execution Date: ${getDate()}
# Execution Time: ${getTime()}
# surveilr version: ${surveilrVersion}
 
`;

  // Ensure the artifacts directory exists
  const dir = TAP_FILE.substring(0, TAP_FILE.lastIndexOf("/"));
  if (dir) {
    await Deno.mkdir(dir, { recursive: true });
  }

  await Deno.writeTextFile(TAP_FILE, header);
  console.log(`✅ TAP header written to ${TAP_FILE}`);
  console.log("🧪 Executing tests...\n");

  const process = new Deno.Command("deno", {
    args: ["test", "-A", "--reporter=tap", ...TEST_FILES],
    stdout: "piped",
    stderr: "piped",
  }).spawn();

  const decoder = new TextDecoder();
  let rawOutput = "";

  // Stream stdout and stderr in parallel to prevent buffer deadlocks
  const stdoutReader = (async () => {
    for await (const chunk of process.stdout) {
      rawOutput += decoder.decode(chunk);
      await Deno.stdout.write(chunk);
    }
  })();

  const stderrReader = (async () => {
    for await (const chunk of process.stderr) {
      rawOutput += decoder.decode(chunk);
      await Deno.stderr.write(chunk);
    }
  })();

  await Promise.all([stdoutReader, stderrReader]);
  const status = await process.status;

  console.log("\n📊 Parsing results and updating artifact...");

  const clean = stripAnsi(rawOutput);
  const parsed: { name: string; passed: boolean }[] = [];

  for (const line of clean.split("\n")) {
    if (/^\s+/.test(line)) continue; // skip indented sub-test lines

    const trimmed = line.trim();
    const pass = trimmed.match(/^ok\s+\d+\s+-\s+(.*)/);
    const fail = trimmed.match(/^not ok\s+\d+\s+-\s+(.*)/);

    if (pass) parsed.push({ name: pass[1], passed: true });
    if (fail) parsed.push({ name: fail[1], passed: false });
  }

  // Write to TAP file
  const tapLines = parsed.map((r) =>
    r.passed ? `ok ${r.name}` : `not ok ${r.name}`,
  );
  const footer = `\n1..${tapLines.length}\n`;
  await Deno.writeTextFile(TAP_FILE, tapLines.join("\n") + footer, {
    append: true,
  });

  // ── Final Summary ──────────────────────────────────────────────
  const passedCount = parsed.filter((r) => r.passed).length;
  const failedCount = parsed.filter((r) => !r.passed).length;
  const total = parsed.length;

  const divider = "─".repeat(40);
  console.log(`\n┌${divider}┐`);
  console.log(`│  📋 TEST SUMMARY${" ".repeat(23)}│`);
  console.log(`├${divider}┤`);
  console.log(`│  Total  : ${String(total).padEnd(28)}│`);
  console.log(`│  ✅ Passed : ${String(passedCount).padEnd(26)}│`);
  console.log(`│  ❌ Failed : ${String(failedCount).padEnd(26)}│`);
  console.log(`└${divider}┘`);

  console.log(
    `\n🏁 Regression tests finished with status: ${status.success ? "SUCCESS" : "FAILURE"}`,
  );
  console.log(`📄 Artifact updated: ${TAP_FILE}\n`);

  return parsed;
}

// ── Deno test entry point ──────────────────────────────────────────────────
// Strategy: use a top-level await to run the child process during module
// evaluation (before Deno starts executing tests), collect pass/fail results,
// then register one Deno.test() per result.  This makes Deno's final summary
// line read "N passed | M failed" instead of "1 passed (N steps)".
const _suiteResults = await runTests();

for (const result of _suiteResults) {
  const { name, passed } = result;
  Deno.test({
    name,
    sanitizeOps: false,
    sanitizeResources: false,
    fn: () => {
      if (!passed) {
        throw new Error(`Test failed: ${name}`);
      }
    },
  });
}
