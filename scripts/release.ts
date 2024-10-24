/// This scripts creates a release for the `x86_64-unknown-linux-musl` target only.

import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import {
  basename,
  dirname,
  join,
} from "https://deno.land/std@0.224.0/path/mod.ts";
import { exists } from "https://deno.land/std@0.213.0/fs/mod.ts";
import { uploadFileToGithub } from "./upload.ts";

// async function installCcache() {
//   const ccacheUrl =
//     "https://github.com/ccache/ccache/releases/download/v4.10.2/ccache-4.10.2-linux-x86_64.tar.xz";
//   const installDir = "/usr/local/bin";

//   $.logStep("Downloading ccache...");
//   await $`wget ${ccacheUrl} -O ccache.tar.xz`;
//   await $`mkdir -p /tmp/ccache`;
//   await $`tar -xvf ccache.tar.xz -C /tmp/ccache --strip-components=1`;
//   await $`rm ccache.tar.xz`;

//   const ccacheBinaryPath = await $`find /tmp/ccache -name 'ccache' -type f`
//     .text();
//   const ccacheBinary = ccacheBinaryPath.trim();

//   if (!ccacheBinary) {
//     $.logError("Error: ccache binary not found in extracted archive.");
//     Deno.exit(1);
//   }

//   $.logStep("Installing ccache to /usr/local/bin...");
//   await $`mv ${ccacheBinary} ${installDir}/ccache`;

//   const ccachePath = Deno.env.get("CCACHE");
//   const ccacheExistsInPath = (await $`which ccache`.quiet()).code;

//   if (!ccachePath && !ccacheExistsInPath) {
//     $.log(
//       "CCACHE not found in the path, setting CCACHE environment variable...",
//     );
//     Deno.env.set("CCACHE", `${installDir}/ccache`);
//     $.log(`CCACHE is now set to ${Deno.env.get("CCACHE")}`);
//   } else {
//     $.log(
//       `CCACHE is already in the path or environment: ${
//         ccachePath || "/usr/local/bin/ccache"
//       }`,
//     );
//   }
// }

async function main() {
  try {
    // await installCcache();

    const baseDir = Deno.cwd();
    const outputDir = join(baseDir, "releases");

    if (!await exists(outputDir)) {
      await Deno.mkdir(outputDir, { recursive: true });
    }

    const srcDir = Deno.env.get("SRC_DIR") || "src/surveilr_ux_cli";
    const minify = Deno.env.get("MINIFY") || "true";

    const ghToken = Deno.env.get("GH_TOKEN") || Deno.args[0];
    const ghTag = Deno.env.get("GH_TAG") || Deno.args[1];
    if (!ghToken) {
      $.logError("GH_TOKEN is not set or was not passed as an arg");
      Deno.exit(1);
    }

    if (!ghTag) {
      $.logError("GH_TAG is not set or was not passed as an arg");
      Deno.exit(1);
    }

    $.logStep(`Compiling surveilr v${ghTag}`);

    await $`rm -rf ${outputDir}*`;

    if (!srcDir) {
      if (!Deno.env.get("INPUT_SRC_DIR")) {
        $.log("No srcDir is set, using repo base dir");
      } else {
        $.logStep(
          `Switching to src dir "${Deno.env.get("INPUT_SRC_DIR")}"`,
        );
        $.cd(Deno.env.get("INPUT_SRC_DIR")!);
      }
    } else {
      $.logStep(`Switching to src dir "${srcDir}"`);
      $.cd(srcDir);
    }

    // take into consideration `x86_64-unknown-linux-gnu` target
    // const targets = ["x86_64-unknown-linux-musl"];
    const targets = ["x86_64-unknown-linux-gnu"];
    console.log({ targets, ghTag, ghToken });

    for (const rustTarget of targets) {
      $.logStep(`Processing target: ${rustTarget}`);

      $.logStep(`Setting up toolchain for ${rustTarget}`);
      const toolchainVersion = Deno.env.get("TOOLCHAIN_VERSION") || "";
      if (toolchainVersion) {
        await $`rustup default ${toolchainVersion}`;
      }
      await $`rustup target add ${rustTarget}`;
      await $`rustup component add rustfmt`;

      $.logStep(`Building for target: ${rustTarget}`);

      const cargoManifest = await $`cargo read-manifest`.text();
      const binaries = JSON.parse(cargoManifest)["targets"]
        .filter((target: { name: string; kind: string }) =>
          target.kind.includes("bin")
        )
        .map((target: { name: string }) => target.name);

      $.logStep(`Found binaries: ${binaries.join(", ")}`);

      for (const binary of binaries) {
        $.logStep(`Building ${binary}...`);
        const features = `--features=all${rustTarget === 'x86_64-unknown-linux-gnu' ? ',deno' : ''}`;
        await $`RUST_BACKTRACE=1 PKG_CONFIG_PATH=/usr/lib/pkgconfig LIBSQLITE3_FLAGS="-DSQLITE_ENABLE_MATH_FUNCTIONS" CARGO_TARGET_DIR="./target" cargo build ${features} --release --target ${rustTarget} --bin ${binary}`;
        const output =
          await $`find target/${rustTarget}/release/ -maxdepth 1 -type f -executable \\( -name "${binary}" -o -name "${binary}.*" \\)`
            .text();

        if (!output) {
          $.logError("Error: Unable to find output");
          Deno.exit(1);
        }

        if (minify === "true") {
          $.logStep(`Minifying ${output}...`);
          await $`strip ${output}`;
          // await $`upx ${output}`;
        }

        $.logStep(`Saving ${output}...`);

        if (rustTarget === "x86_64-unknown-linux-musl") {
          $.logStep(`Packaging ${binary} for ${rustTarget}...`);
          const tarName = `resource-surveillance_${ghTag}_${rustTarget}.tar.gz`;
          await $`tar -czvf ${outputDir}/${tarName} -C ${dirname(output)} ${
            basename(output)
          }`;
          await uploadFileToGithub(ghToken, ghTag, `${outputDir}/${tarName}`);
        } else if (rustTarget === "x86_64-unknown-linux-gnu") {
          $.logStep(`Packaging ${binary} for ${rustTarget}...`);
          const tarName = `resource-surveillance-ts_${ghTag}_${rustTarget}.tar.gz`;
          await $`sudo tar -czvf ${outputDir}/${tarName} -C ${dirname(output)} ${
            basename(output)
          }`;
          await uploadFileToGithub(ghToken, ghTag, `${outputDir}/${tarName}`);
        }
        else if (rustTarget === "x86_64-pc-windows-gnu") {
          $.logStep(`Packaging ${binary} for Windows...`);
          const zipName = `resource-surveillance_${ghTag}_${rustTarget}.zip`;
          await $`zip ${outputDir}/${zipName} ${output}`;
          await uploadFileToGithub(ghToken, ghTag, `${outputDir}/${zipName}`);
        } else {
          $.logError(
            `Unsupported target for packaging: ${rustTarget}`,
          );
          Deno.exit(1);
        }

        await $`rm ${output}`;
      }
    }
  } catch (err) {
    $.logError("Command exited with non-zero exit code", err);
    Deno.exit(1);
  }
}

// after a compresses a file, upload it directly
// that is, create a function called uploadFileToGithub, take a tag, token and file path, in the function, check if the tag has been created at first,
// if yes, upload the file to that tag
// else create the tag and upload file

main();
