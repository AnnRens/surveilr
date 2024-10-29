import { processSqleanAssets } from "./sqlean.ts";
import { processHtmlAssets } from "./sqlite-html.ts";
import { processUrlAssets } from "./sqlite-url.ts";

async function main() {
  console.log("🚀 Starting the download and extraction process...");
  await processSqleanAssets();
  await processHtmlAssets();
  await processUrlAssets();
  console.log("🎉 All assets downloaded and extracted successfully.");
}

main();
