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
  } catch (error) {
    return "Unknown Version";
  }
}

async function runTests() {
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

  try {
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

    // Stream stdout and stderr in parallel to prevent buffer deadlocks and show live progress
    const stdoutReader = (async () => {
      for await (const chunk of process.stdout) {
        const text = decoder.decode(chunk);
        rawOutput += text;
        await Deno.stdout.write(chunk);
      }
    })();

    const stderrReader = (async () => {
      for await (const chunk of process.stderr) {
        const text = decoder.decode(chunk);
        rawOutput += text;
        await Deno.stderr.write(chunk);
      }
    })();

    await Promise.all([stdoutReader, stderrReader]);
    const status = await process.status;

    console.log("\n📊 Parsing results and updating artifact...");

    const clean = stripAnsi(rawOutput);
    const lines = clean.split("\n");
    const results: string[] = [];

    for (const line of lines) {
      if (/^\s+/.test(line)) continue;

      const trimmed = line.trim();
      const pass = trimmed.match(/^ok\s+\d+\s+-\s+(.*)/);
      const fail = trimmed.match(/^not ok\s+\d+\s+-\s+(.*)/);

      if (pass) results.push(`ok ${pass[1]}`);
      if (fail) results.push(`not ok ${fail[1]}`);
    }

    const footer = `\n1..${results.length}\n`;
    await Deno.writeTextFile(TAP_FILE, results.join("\n") + footer, {
      append: true,
    });

    console.log(
      `\n🏁 Regression tests finished with status: ${status.success ? "SUCCESS" : "FAILURE"}`,
    );
    console.log(`📄 Artifact updated: ${TAP_FILE}\n`);

    if (!status.success) {
      Deno.exit(status.code);
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.error(`\n❌ Error during test execution: ${message}`);
    Deno.exit(1);
  }
}

await runTests();
