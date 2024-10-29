import { processSqleanAssets } from "./sqlean.ts";
import { processHtmlAssets } from "./sqlite-html.ts";

async function main() {
  console.log("🚀 Starting the download and extraction process...");
  await processSqleanAssets();
  await processHtmlAssets();
  console.log("🎉 All assets downloaded and extracted successfully.");
}

main();
