import { basename, join } from "https://deno.land/std@0.224.0/path/mod.ts";
import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";

export async function uploadBinaries(ghToken: string, ghTag: string) {
    if (!ghToken) {
        console.error("Error: GH_TOKEN is not set.");
        Deno.exit(1);
    }

    if (!ghTag) {
        console.error("Error: GH_TAG is not set.");
        Deno.exit(1);
    }

    const owner = "opsfolio";
    const repo = "releases.opsfolio.com";
    const releaseTitle = `surveilr ${ghTag}`;
    const releaseNotes =
        `Release notes for Resource Surveillance (\`surveilr\`) ${ghTag}`;
    const baseDir = Deno.cwd();
    const releasesDir = join(baseDir, "releases");

    const createReleaseResponse = await fetch(
        `https://api.github.com/repos/${owner}/${repo}/releases`,
        {
            method: "POST",
            headers: {
                "Authorization": `token ${ghToken}`,
                "Accept": "application/vnd.github.v3+json",
            },
            body: JSON.stringify({
                tag_name: ghTag,
                name: releaseTitle,
                body: releaseNotes,
                draft: false,
                prerelease: false,
            }),
        },
    );

    if (!createReleaseResponse.ok) {
        console.error(
            "Failed to create release:",
            await createReleaseResponse.text(),
        );
        Deno.exit(1);
    }

    const createReleaseData = await createReleaseResponse.json();
    const uploadUrl = createReleaseData.upload_url.replace("{?name,label}", "");

    if (!uploadUrl) {
        console.error("Error: Upload URL is not available.");
        Deno.exit(1);
    }

    $.cd(releasesDir);

    for await (const file of Deno.readDir(releasesDir)) {
        if (
            file.isFile && file.name.includes(`resource-surveillance${ghTag}`)
        ) {
            console.log(`Uploading ${file.name}...`);

            const filePath = join(releasesDir, file.name);
            const fileData = await Deno.readFile(filePath);

            const uploadResponse = await fetch(
                `${uploadUrl}?name=${basename(file.name)}`,
                {
                    method: "POST",
                    headers: {
                        "Authorization": `token ${ghToken}`,
                        "Content-Type": "application/octet-stream",
                    },
                    body: fileData,
                },
            );

            if (!uploadResponse.ok) {
                console.error(
                    `Failed to upload ${file.name}:`,
                    await uploadResponse.text(),
                );
            } else {
                console.log(`Successfully uploaded ${file.name}`);
            }
        }
    }

    console.log("All files processed");
}

// // Run this script locally
// import { join, basename } from "https://deno.land/std@0.224.0/path/mod.ts";
// import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";

// // Ensure required environment variables are set
// const ghToken = Deno.env.get("GH_TOKEN");
// const ghTag = Deno.env.get("GH_TAG");

// if (!ghToken) {
//   console.error("Error: GH_TOKEN is not set.");
//   Deno.exit(1);
// }

// if (!ghTag) {
//   console.error("Error: GH_TAG is not set.");
//   Deno.exit(1);
// }

// // Variables
// const owner = "opsfolio";
// const repo = "releases.opsfolio.com";
// const releaseTitle = `surveilr ${ghTag}`;
// const releaseNotes = `Release notes for Resource Surveillance (\`surveilr\`) ${ghTag}`;
// const baseDir = Deno.cwd();
// const targetReleaseDir = join(baseDir, "target/release");

// // Create GitHub release
// const createReleaseResponse = await fetch(`https://api.github.com/repos/${owner}/${repo}/releases`, {
//   method: "POST",
//   headers: {
//     "Authorization": `token ${ghToken}`,
//     "Accept": "application/vnd.github.v3+json",
//   },
//   body: JSON.stringify({
//     tag_name: ghTag,
//     name: releaseTitle,
//     body: releaseNotes,
//     draft: false,
//     prerelease: false,
//   }),
// });

// if (!createReleaseResponse.ok) {
//   console.error("Failed to create release:", await createReleaseResponse.text());
//   Deno.exit(1);
// }

// // Extract the upload URL for assets from the response
// const createReleaseData = await createReleaseResponse.json();
// const uploadUrl = createReleaseData.upload_url.replace("{?name,label}", "");

// if (!uploadUrl) {
//   console.error("Error: Upload URL is not available.");
//   Deno.exit(1);
// }

// // Navigate to the target release directory
// $.cd(targetReleaseDir);

// // File to compress and upload
// const fileName = "surveilr";
// const filePath = join(targetReleaseDir, fileName);

// // Check if the file exists
// try {
//   await Deno.stat(filePath);
// } catch (error) {
//   if (error instanceof Deno.errors.NotFound) {
//     console.error(`Error: File ${fileName} not found in ${targetReleaseDir}`);
//     Deno.exit(1);
//   } else {
//     throw error;
//   }
// }

// // Create a compressed tar.gz version of the surveilr file using Deno.Command
// const tarFileName = `${fileName}_${ghTag}.tar.gz`;
// const tarFilePath = join(targetReleaseDir, tarFileName);

// const tarCommand = new Deno.Command("tar", {
//   args: ["-czvf", tarFilePath, fileName],
//   cwd: targetReleaseDir,
// });

// const { success, stderr } = await tarCommand.output();

// if (success) {
//   console.log(`Successfully created tar.gz file: ${tarFileName}`);
// } else {
//   console.error("Error creating tar.gz file:", new TextDecoder().decode(stderr));
//   Deno.exit(1);
// }

// // Read the compressed tar.gz file data
// const compressedFileData = await Deno.readFile(tarFilePath);

// // Upload the compressed file to the GitHub release
// console.log(`Uploading ${tarFileName}...`);

// const uploadResponse = await fetch(`${uploadUrl}?name=${basename(tarFileName)}`, {
//   method: "POST",
//   headers: {
//     "Authorization": `token ${ghToken}`,
//     "Content-Type": "application/octet-stream",
//   },
//   body: compressedFileData,
// });

// if (!uploadResponse.ok) {
//   console.error(`Failed to upload ${tarFileName}:`, await uploadResponse.text());
//   Deno.exit(1);
// } else {
//   console.log(`Successfully uploaded ${tarFileName}`);
// }

// console.log("All files have been processed.");
