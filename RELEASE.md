# Guide to Creating and Documenting a New Release for `surveilr`.

This guide details the steps necessary to create, document, and announce a new release for `surveilr`.

## **Prerequisites**
Before starting, ensure the following tools and permissions are set up:

1. **Docker**: For building and managing containers.
2. **Rust**: Required for compiling the core application.
3. **Just**: A task runner to execute predefined tasks in `Justfile`.
4. **GitHub Token**: A fine-grained access token with the following permissions:
   - `repo`: For repository access.
   - `user`: For user information access.
   - `actions`: For triggering workflows.
5. **Deno**: For running the release script and executing tests.

---

## **Documenting the Release**

For every new release, there _should_ be detailed documentation explaining what was changed and what was added. If new SQLite functions were added, they can be described in brief, but look at the `generate_docs` macro to add detailed documentation to it and you can then point to this in the release notes. The canonical release notes should be created in `www.surveilr.com` repo.

Follow these steps:

### **1. Add Release Notes**
1. Switch to the `www.surveilr.com` repository:
   ```bash
   cd www.surveilr.com/lib/std/docs/release
   ```

2. Create a new markdown file with the version name (e.g., `v2.4.5.md`):
   ```bash
   touch v2.4.5.md
   ```

3. Use clear and descriptive language to outline:
   - New features.
   - Changes or improvements.
   - Bug fixes.
   - Deprecations or breaking changes.

4. Use ChatGPT or other tools to refine the notes for readability.

5. Push the changes to the repository:
   ```bash
   git commit -am "Add release notes for v2.4.5"
   git push origin main
   ```

### **2. Update the RSSD Bootstrap**
- Go back to the `surveilr` development environment, then update the `bootstrap.sql` file with any new model changes:
  ```bash
  cd resource-surveiilance
  just models
  ```

---

## **Steps for Creating a New Release**

### **1. Version Update**
- Locate the root [`Cargo.toml`](./Cargo.toml) file and update the `version` field:
  - **Patch Update**: Increment the patch number (e.g., `v1.2.3` → `v1.2.4`) for continuous features or dependency changes.
  - **Minor Update**: Increment the minor version (e.g., `v1.2.3` → `v1.3.0`) if there are significant updates such as major dependency upgrades (`sqlpage`, `rusqlite`, `pgwire`).
  - **Major Update**: Increment the major version if there are breaking changes.

### **2. Running the Release Script**
The release process involves using a Deno script to build and tag the release.

1. Navigate to the `surveilr` repository:
   ```bash
   cd surveilr
   ```

2. Push your changes:
   ```bash
   git commit -am "Update version to <new_version>"
   git push origin main
   ```

3. Set up the GitHub token:
   ```bash
   export GH_TOKEN="<TOKEN>"
   ```

4. Execute the release script:
   ```bash
   deno run -A scripts/releasectl.ts <new_version>
   ```
   - This script will:
     1. Pull the latest code.
     2. Trigger the `just` task to build the Docker container.
     3. Build the release binary for the `x86_64-unknown-linux-gnu` target.
     4. Create and push a new tag with the version number.
   - The tag triggers a [GitHub workflow](https://github.com/opsfolio/releases.opsfolio.com/blob/main/.github/workflows/release.yml) to build binaries for other targets (`x86_64-pc-windows-msvc` and `x86_64-apple-darwin`).

---


## **Testing the Release**

For every new release, all `assurance` tests **MUST** pass and new ones **MUST** be added to validate the new features. CI tests have been placed in `www.surveilr.com` repo to validate this, in addition to this, the developer **MUST** run the tests on his machine and on two to three newly provisoned machines (Use WSL to provision new Linux instances). If the tests fail, figure out the issue and repeat steps 1 and 2 if need be until the tests all pass.

### **1. Local Testing**
1. Switch to the `www.surveilr.com` repository:
   ```bash
   cd www.surveilr.com
   ```

2. Install or upgrade `surveilr` with the new version.

3. Run the assurance tests:
   ```bash
   deno test -A ./lib/assurance --fail-fast
   ```
   - Ensure all tests pass before proceeding.

### **2. Add New Test Cases**
1. Add test cases for any new features:
   ```bash
   cd www.surveilr.com/lib/assurance
   ```
2. Create a new test file (e.g., `new_feature_test.ts`) or update existing test files.
3. Run the tests to validate:
   ```bash
   deno test -A ./lib/assurance
   ```

### **3. Cross-Machine Testing**
- Test the release on multiple environments:
  1. Use WSL to provision new Linux instances.
  2. Validate the binaries on Windows, macOS, and Linux.

---

## **Announcing the Release**

Communicate the release to the wider community:

1. Visit the [releases page](https://github.com/opsfolio/releases.opsfolio.com/releases) for the created tag.
2. Copy the release notes from the markdown file created earlier in step 2 of [documenting the release](#documenting-the-release).
3. Share the release in the Discord [`#announcements`](https://discord.com/channels/1289045809559638087/1289047560203276321) channel:
   - Tag `@everyone`.
   - Provide a brief summary (3-4 lines) of the release.
   - Paste the notes and send the message.

---