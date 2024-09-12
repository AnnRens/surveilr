import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import { Command } from "https://deno.land/x/cliffy@v1.0.0-rc.4/command/mod.ts";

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

//TODO: 1. create a simple CLI tool for releases
//TODO: 2. "aarch64-unknown-linux-gnu" target, see more here: https://github.com/secutils-dev/secutils/blob/main/Dockerfile.aarch64-unknown-linux-musl
function surveilrReleaseAction(
  options: {
    targets:
      | string[]
      | readonly ["aarch64-unknown-linux-gnu", "x86_64-unknown-linux-musl"];
    readonly tag: string;
  },
) {
  console.log("Targets:", options.targets);
  console.log("Tag:", options.tag);
}

await new Command()
  .name("releasectl")
  .version("1.0.0")
  .description("surveilr release controller")
  .command(
    "create",
    "Initiate the release process",
  )
  .option(
    "-t, --targets <target:string[]>",
    "Targets to create releases for",
    {
      default: ["aarch64-unknown-linux-gnu", "x86_64-unknown-linux-musl"],
    },
  )
  .option("-g, --tag [type:string]", "Version of the new release", {
    required: true,
  })
  .action((options) => {
    if (typeof options.tag !== "string") {
      throw new Error("Tag must be a string.");
    }
    surveilrReleaseAction({
      targets: options.targets,
      tag: options.tag,
    });
  });
