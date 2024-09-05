import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";
import {
    basename,
    dirname,
    join,
} from "https://deno.land/std@0.224.0/path/mod.ts";
import { exists } from "https://deno.land/std@0.213.0/fs/mod.ts";
import { uploadBinaries } from "./upload.ts";

async function main() {
    try {
        const baseDir = Deno.cwd();
        const outputDir = join(baseDir, "releases");
        const srcDir = Deno.env.get("SRC_DIR") || "src/surveilr_ux_cli";
        const minify = Deno.env.get("MINIFY") || "true";

        const ghToken = Deno.env.get("GH_TOKEN") || Deno.args[0];
        const ghTag = Deno.env.get("GH_TAG") || Deno.args[1];
        if (!ghToken) {
            $.logError("GH_TOKEN is not set or was not passed as an arg");
        }

        if (!ghTag) {
            $.logError("GH_TAG is not set or was not passed as an arg");
        }

        $.logStep(`Compiling surveilr v${ghTag}`);

        await $`rm -rf ${outputDir}*`;

        if (!srcDir) {
            if (!Deno.env.get("INPUT_SRC_DIR")) {
                $.log("No srcDir is set, using repo base dir");
            } else {
                $.log(
                    `Switching to src dir "${Deno.env.get("INPUT_SRC_DIR")}"`,
                );
                $.cd(Deno.env.get("INPUT_SRC_DIR")!);
            }
        } else {
            $.log(`Switching to src dir "${srcDir}"`);
            $.cd(srcDir);
        }

        const targets = ["x86_64-unknown-linux-musl"];

        for (const rustTarget of targets) {
            $.log(`Processing target: ${rustTarget}`);

            $.log(`Setting up toolchain for ${rustTarget}`);
            const toolchainVersion = Deno.env.get("TOOLCHAIN_VERSION") || "";
            if (toolchainVersion) {
                await $`rustup default ${toolchainVersion}`;
            }
            await $`rustup target add ${rustTarget}`;
            await $`rustup component add rustfmt`;

            $.log(`Building for target: ${rustTarget}`);

            const cargoManifest = await $`cargo read-manifest`.text();
            const binaries = JSON.parse(cargoManifest)["targets"]
                .filter((target: { name: string; kind: string }) =>
                    target.kind.includes("bin")
                )
                .map((target: { name: string }) => target.name);

            $.log(`Found binaries: ${binaries.join(", ")}`);

            for (const binary of binaries) {
                $.log(`Building ${binary}...`);

                await $`RUST_BACKTRACE=1 PKG_CONFIG_PATH=/usr/lib/pkgconfig CARGO_TARGET_DIR="./target" cargo build --release --target ${rustTarget} --bin ${binary}`;
                const output =
                    await $`find target/${rustTarget}/release/ -maxdepth 1 -type f -executable \\( -name "${binary}" -o -name "${binary}.*" \\)`
                        .text();

                if (!output) {
                    $.log("Error: Unable to find output");
                    Deno.exit(1);
                }

                if (minify === "true") {
                    $.log(`Minifying ${output}...`);
                    await $`strip ${output}`;
                    await $`upx ${output}`;
                }

                $.log(`Saving ${output}...`);

                if (rustTarget === "x86_64-unknown-linux-musl") {
                    $.log(`Packaging ${binary} for Linux...`);
                    const tarName = `resource-surveillance_${
                        Deno.env.get("GH_TAG")
                    }_${rustTarget}.tar.gz`;
                    await $`tar -czvf ${outputDir}/${tarName} -C ${
                        dirname(output)
                    } ${basename(output)}`;
                } else if (rustTarget === "x86_64-pc-windows-gnu") {
                    $.log(`Packaging ${binary} for Windows...`);
                    const zipName = `resource-surveillance_${
                        Deno.env.get("GH_TAG")
                    }_${rustTarget}.zip`;
                    await $`zip ${outputDir}/${zipName} ${output}`;
                } else {
                    $.log(
                        `Error: Unsupported target for packaging: ${rustTarget}`,
                    );
                    Deno.exit(1);
                }

                if (!await exists(outputDir)) {
                    await Deno.mkdir(outputDir, { recursive: true });
                }

                await $`mv ${output} ${outputDir}`;
            }
        }

        // $.cd(baseDir);
        // $.cd("./releases");
        // await $`${baseDir}/upload.sh`;
        await uploadBinaries(ghToken, ghTag);
    } catch (err) {
        console.error("Command exited with non-zero exit code", err);
        Deno.exit(1);
    }
}

main();
