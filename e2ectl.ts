#!/usr/bin/env -S deno run --allow-read --allow-write --allow-env --allow-run --allow-net

import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";

// # TODO: automatically upgrade surveilr
// # TODO add tap tests from just file
// adming merge command
// # TODO: commands
// # 1. add notebook orchestration: surveilr orchestrate notebooks --cell="%htmlAnchors%" -a "key1=value1" -a "name=starting"
// # 2. IMAP
// # 3. use the piping method to execute orchestration
// # 4. add multitenancy tests

const mode = Deno.args[0] || "local";
const E2E_TEST_DIR = "surveilr_e2e_test";
const REPO_URL =
    "https://github.com/opsfolio/resource-surveillance-commons.git";
const REPO_DIR = "resource-surveillance-commons";
const ZIP_URL =
    "https://synthetichealth.github.io/synthea-sample-data/downloads/10k_synthea_covid19_csv.zip";
const ZIP_FILE = "10k_synthea_covid19_csv.zip";
const INGEST_DIR = "ingest";

async function commandExists(command: string): Promise<boolean> {
    try {
        await $`which ${command}`.quiet();
        return true;
    } catch {
        return false;
    }
}

// Step 1: Check if surveilr is installed, if not, install it
if (!(await commandExists("surveilr"))) {
    console.log(
        "==> surveilr not found or not executable, installing surveilr...",
    );
    await $`curl -sL https://raw.githubusercontent.com/opsfolio/releases.opsfolio.com/main/surveilr/install.sh | sh`;
    console.log("==> surveilr installed successfully.");
    await $`surveilr --version`;
} else {
    console.log("==> surveilr is already installed.");
    await $`surveilr --version`;
}

// Step 3: Clone the RSC repository or use existing directory
if (mode === "local") {
    if (await Deno.stat(REPO_DIR).catch(() => false)) {
        console.log(
            "==> Repository directory already exists, moving into it...",
        );
        Deno.chdir(REPO_DIR);
    } else {
        console.log(`==> Cloning the repository from ${REPO_URL}...`);
        await $`git clone ${REPO_URL}`;
        console.log("==> Repository cloned successfully.");
        Deno.chdir(REPO_DIR);
    }
} else {
    console.log(
        "==> Running in CI/CD mode, skipping repository cloning and change directory steps.",
    );
}

// Step 2: Set up the E2E test directory
await $`rm -rf ${E2E_TEST_DIR}`;
await Deno.mkdir(E2E_TEST_DIR, { recursive: true });
Deno.chdir(E2E_TEST_DIR);

// Step 4: Download the necessary data file
if (await Deno.stat(ZIP_FILE).catch(() => false)) {
    console.log("==> Data file already exists, skipping download.");
} else {
    console.log(`==> Downloading the data file from ${ZIP_URL}...`);
    await $`wget ${ZIP_URL}`;
    console.log("==> Data file downloaded successfully.");
}

// Verify if the ZIP file exists before unzipping
if (await Deno.stat(ZIP_FILE).catch(() => false)) {
    console.log("==> Preparing the ingest directory and unzipping data...");
    await Deno.mkdir(INGEST_DIR, { recursive: true });
    await $`unzip ${ZIP_FILE} -d ${INGEST_DIR}`;
    console.log("==> Data unzipped successfully.");
} else {
    console.error(`==> Error: Data file ${ZIP_FILE} does not exist.`);
    Deno.exit(1);
}

// Step 6: Run the ingest command with surveilr
console.log("==> Running the ingest command with surveilr...");
await $`surveilr ingest files -r ./${INGEST_DIR}`;
console.log("==> Ingest command executed successfully.");

// Step 7: Run the transform-csv command with surveilr
console.log("==> Running the transform-csv command with surveilr...");
await $`surveilr orchestrate transform-csv`;
console.log("==> Transform-csv command executed successfully.");

// Step 7 (Repeated): Run the transform-csv command again to test syncing
console.log("==> Running the transform-csv command again to test syncing");
await $`surveilr orchestrate transform-csv`;
console.log("==> Transform-csv command executed again successfully.");

// Step 8: Run the de-identification orchestration command with surveilr
console.log(
    "==> Running the de-identification orchestration command with surveilr...",
);
await $`surveilr orchestrate -n "dd" -s https://raw.githubusercontent.com/opsfolio/resource-surveillance-commons/main/pattern/privacy/anonymize-sample/de-identification/deidentification.sql -s ${REPO_DIR}/pattern/privacy/anonymize-sample/de-identification/`;
console.log(
    "==> De-identification orchestration command executed successfully.",
);

console.log("==> E2E testing completed successfully.");

// Cleanup
Deno.chdir("..");
await $`rm -rf ${E2E_TEST_DIR}`;
