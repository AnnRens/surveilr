import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";

await $`git pull`;

await $`sudo rm -rf releases/*`;

const GH_TAG = Deno.args[0]; // first arg
if (!GH_TAG) {
  $.logError("GH_TAG argument is required.");
  Deno.exit(1);
}
Deno.env.set("GH_TAG", GH_TAG);

if (!Deno.env.get("GH_TOKEN")) {
  $.logError("GH_TOKEN env is not set.");
}

await $`sudo --preserve-env=GH_TOKEN,GH_TAG just release`;
