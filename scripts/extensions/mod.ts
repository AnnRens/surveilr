import { processSqleanAssets } from "./sqlean.ts";
import { processHtmlAssets } from "./sqlite-html.ts";
import { processUrlAssets } from "./sqlite-url.ts";
import { processHttpAssets } from "./sqlite-http.ts";
import { processLinesAssets } from "./lines.ts";
// import { processHashesAssets } from "./hashes.ts";
// import { processLitejqAssets } from "./litejq.ts";
import { processJsonschemaAssets } from "./jsonschema.ts";

async function main() {
  console.log("🚀 Starting the download and extraction process...");
  await processSqleanAssets();
  await processHtmlAssets();
  await processUrlAssets();
  await processHttpAssets();
  await processLinesAssets();
  // await processHashesAssets();
  // await processLitejqAssets();
  await processJsonschemaAssets();
  console.log("🎉 All assets downloaded and extracted successfully.");
}

main();
