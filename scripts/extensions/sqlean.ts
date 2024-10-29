import { ensureDir, exists } from "https://deno.land/std@0.107.0/fs/mod.ts";
import { decompress } from "https://deno.land/x/zip@v1.2.2/mod.ts";

import {
    cyan,
    green,
    red,
    yellow,
} from "https://deno.land/std@0.107.0/fmt/colors.ts";

const DESTINATION_PATH =
    `${Deno.cwd()}/src/resource_serde/src/functions/extensions/sqlean`;

const ASSETS = [
    { name: "sqlean-win-x64.zip", folder: "windows" },
    { name: "sqlean-linux-x86.zip", folder: "linux" },
    { name: "sqlean-macos-x86.zip", folder: "macos" },
];

async function prepareDestination() {
    if (await exists(DESTINATION_PATH)) {
      console.log(yellow("🗑️ Removing existing sqlean directory..."));
      await Deno.remove(DESTINATION_PATH, { recursive: true });
      console.log(green("✅ Existing directory removed."));
    }
    await ensureDir(DESTINATION_PATH);
  }  

async function fetchLatestRelease() {
    console.log(yellow("🔄 Fetching the latest release from GitHub..."));
    try {
        const response = await fetch(
            "https://api.github.com/repos/nalgeon/sqlean/releases/latest",
        );
        if (!response.ok) {
            throw new Error("Failed to fetch latest release information");
        }
        const data = await response.json();
        console.log(green("✅ Successfully fetched release information."));
        return data;
    } catch (error) {
        console.error(red("❌ Error fetching latest release:"), error.message);
        throw error;
    }
}

async function downloadAndExtractAsset(assetUrl: string, osFolder: string) {
    const fullPath = `${DESTINATION_PATH}/${osFolder}`;
    await ensureDir(fullPath);

    const fileName = assetUrl.split("/").pop();
    const filePath = `${fullPath}/${fileName}`;

    try {
        console.log(cyan(`⬇️ Downloading ${fileName}...`));
        const response = await fetch(assetUrl);
        if (!response.body) {
            throw new Error("Failed to download asset");
        }

        const file = await Deno.open(filePath, { create: true, write: true });
        await response.body.pipeTo(file.writable);
        console.log(green(`✅ Downloaded ${fileName} successfully.`));

        console.log(cyan(`📦 Extracting ${fileName}...`));
        await decompress(filePath, fullPath);
        console.log(
            green(`✅ Successfully extracted ${fileName} to ${osFolder}.`),
        );

        await Deno.remove(filePath);
        console.log(green(`🗑️ Cleaned up ${fileName} after extraction.`));
    } catch (error) {
        console.error(red(`❌ Error handling ${fileName}:`), error.message);
        throw error;
    }
}

export async function processSqleanAssets() {
    await prepareDestination();
    try {
        const releaseData = await fetchLatestRelease();

        for (const asset of ASSETS) {
            const releaseAsset = releaseData.assets.find((
                a: { name: string },
            ) => a.name === asset.name);
            if (releaseAsset) {
                console.log(
                    yellow(
                        `🚀 Processing ${asset.name} for ${asset.folder}...`,
                    ),
                );
                await downloadAndExtractAsset(
                    releaseAsset.browser_download_url,
                    asset.folder,
                );
            } else {
                console.warn(
                    red(`⚠️ Asset ${asset.name} not found in latest release.`),
                );
            }
        }
        console.log(
            green("🎉 All assets downloaded and extracted successfully."),
        );
    } catch (error) {
        console.error(red("❌ Process failed:"), error.message);
    }
}