import { $ } from "https://deno.land/x/dax@0.30.0/mod.ts";
import { ensureDir, exists } from "https://deno.land/std@0.107.0/fs/mod.ts";
import { red, green, yellow, cyan } from "https://deno.land/std@0.107.0/fmt/colors.ts";

const DESTINATION_PATH = `${Deno.cwd()}/src/resource_serde/src/functions/extensions/litejq`;
const ASSETS = [
  { name: "litejq-v0.1.0-Darwin-arm64.zip", folder: "macos", isZip: true },
  { name: "litejq-v0.1.0-Linux-aarch64.zip", folder: "linux", isZip: true },
];

async function prepareDestination() {
  if (await exists(DESTINATION_PATH)) {
    console.log(yellow("🗑️ Removing existing litejq directory..."));
    await Deno.remove(DESTINATION_PATH, { recursive: true });
    console.log(green("✅ Existing directory removed."));
  }
  await ensureDir(DESTINATION_PATH);
}

async function fetchLatestRelease() {
  console.log(yellow("🔄 Fetching the latest litejq release..."));
  const response = await fetch("https://api.github.com/repos/Florents-Tselai/liteJQ/releases/latest");
  if (!response.ok) throw new Error("Failed to fetch release information");
  console.log(green("✅ liteJQ release fetched successfully."));
  return response.json();
}

async function downloadAndExtractAsset(assetUrl: string, osFolder: string) {
  const fullPath = `${DESTINATION_PATH}/${osFolder}`;
  await ensureDir(fullPath);

  const fileName = assetUrl.split("/").pop();
  const filePath = `${fullPath}/${fileName}`;

  console.log(cyan(`⬇️ Downloading ${fileName}...`));
  const response = await fetch(assetUrl);
  if (!response.body) throw new Error("Failed to download asset");

  const file = await Deno.open(filePath, { create: true, write: true });
  await response.body.pipeTo(file.writable);
  console.log(green(`✅ Downloaded ${fileName}.`));

  console.log(cyan(`📦 Extracting ${fileName}...`));
  await $`unzip -o ${filePath} -d ${fullPath}`;
  await Deno.remove(filePath);
  console.log(green(`🗑️ Cleaned up ${fileName} after extraction.`));
}

export async function processLitejqAssets() {
  await prepareDestination();
  const releaseData = await fetchLatestRelease();
  for (const asset of ASSETS) {
    const releaseAsset = releaseData.assets.find((a: { name: string }) => a.name === asset.name);
    if (releaseAsset) await downloadAndExtractAsset(releaseAsset.browser_download_url, asset.folder);
    else console.warn(red(`⚠️ Asset ${asset.name} not found.`));
  }
}