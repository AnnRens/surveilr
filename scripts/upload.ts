/// Creates a Github tag, then uploads the generated binaries which then trigger the release creation for other platforms
import { basename, join } from "https://deno.land/std@0.224.0/path/mod.ts";
import { $ } from "https://deno.land/x/dax@0.39.2/mod.ts";

export async function uploadBinaries(
  ghToken: string,
  ghTag: string,
  outputDir: string | null,
) {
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
  const releasesDir = outputDir || join(baseDir, "releases");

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
    $.logError(
      "Failed to create release:",
      await createReleaseResponse.text(),
    );
    Deno.exit(1);
  }
  $.logStep(`Created Release notes and tag`);

  const createReleaseData = await createReleaseResponse.json();
  const uploadUrl = createReleaseData.upload_url.replace("{?name,label}", "");

  if (!uploadUrl) {
    $.logError("Error: Upload URL is not available.");
    Deno.exit(1);
  }

  $.logStep(`Moving into release directory: ${releasesDir}`);
  $.cd(releasesDir);
  $`ls -la`;

  for await (const file of Deno.readDir(releasesDir)) {
    if (
      file.isFile && file.name.includes(`resource-surveillance${ghTag}`)
    ) {
      $.logStep(`Uploading ${file.name}...`);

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
        $.logError(
          `Failed to upload ${file.name}:`,
          await uploadResponse.text(),
        );
      } else {
        $.logStep(`Successfully uploaded ${file.name}`);
      }
    }
  }

  console.log("All files processed");
}
export async function uploadFileToGithub(
  ghToken: string,
  ghTag: string,
  filePath: string,
) {
  const owner = "opsfolio";
  const repo = "releases.opsfolio.com";
  const baseUrl = `https://api.github.com/repos/${owner}/${repo}`;

  $.logStep(`Checking if tag ${ghTag} exists...`);
  const tagCheckResponse = await fetch(`${baseUrl}/git/refs/tags/${ghTag}`, {
    headers: {
      Authorization: `token ${ghToken}`,
      Accept: "application/vnd.github.v3+json",
    },
  });

  let releaseUrl: string | null = null;

  if (tagCheckResponse.ok) {
    $.logStep(`Tag ${ghTag} exists, finding the release...`);
    const releasesResponse = await fetch(`${baseUrl}/releases/tags/${ghTag}`, {
      headers: {
        Authorization: `token ${ghToken}`,
        Accept: "application/vnd.github.v3+json",
      },
    });

    if (releasesResponse.ok) {
      const releaseData = await releasesResponse.json();
      releaseUrl = releaseData.upload_url.replace("{?name,label}", "");
    } else {
      $.logError(`Failed to find release for tag ${ghTag}.`);
      Deno.exit(1);
    }
  } else {
    $.logStep(`Tag ${ghTag} does not exist, creating release...`);
    const createReleaseResponse = await fetch(`${baseUrl}/releases`, {
      method: "POST",
      headers: {
        Authorization: `token ${ghToken}`,
        Accept: "application/vnd.github.v3+json",
      },
      body: JSON.stringify({
        tag_name: ghTag,
        name: `Release ${ghTag}`,
        body: `Release notes for Resource Surveillance ${ghTag}`,
        draft: false,
        prerelease: false,
      }),
    });

    if (createReleaseResponse.ok) {
      const releaseData = await createReleaseResponse.json();
      releaseUrl = releaseData.upload_url.replace("{?name,label}", "");
    } else {
      $.logError(
        `Failed to create release for tag ${ghTag}:`,
        await createReleaseResponse.text(),
      );
      Deno.exit(1);
    }
  }

  if (releaseUrl) {
    $.logStep(`Uploading file ${basename(filePath)} to release ${ghTag}...`);
    const fileData = await Deno.readFile(filePath);

    const uploadResponse = await fetch(
      `${releaseUrl}?name=${basename(filePath)}`,
      {
        method: "POST",
        headers: {
          Authorization: `token ${ghToken}`,
          "Content-Type": "application/octet-stream",
        },
        body: fileData,
      },
    );

    if (!uploadResponse.ok) {
      $.logError(
        `Failed to upload file ${basename(filePath)}:`,
        await uploadResponse.text(),
      );
      Deno.exit(1);
    } else {
      $.logStep(
        `Successfully uploaded ${basename(filePath)} to release ${ghTag}`,
      );
    }
  }
}

// await uploadFileToGithub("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", "0.13.6", "/home/baasit/resource-surveillance/surveilr_openssl_test.tar.gz");
