# Guide to Creating and Documenting a New Release for `surveilr`

This guide details the steps necessary to create, document, and announce a new release for `surveilr`.

## **Prerequisites**
Before starting, ensure you have:

1. **Write access** to the `surveilr/surveilr` repository to trigger GitHub Actions workflows.
2. **GitHub Secrets** configured in the repository:
   - `GH_PAT`: Personal access token with write access to `surveilr/packages` repo.
   - This is already set up and allows the workflow to upload binaries to the packages repository.

**Note**: The release process is now fully automated via GitHub Actions. You no longer need Docker, Rust, Just, or Deno installed locally to create a release. These tools are used by the GitHub Actions runners.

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

### **2. Prepare the Release (Local)**

1. Ensure you're on the main branch with the latest changes:
   ```bash
   git checkout main && git pull
   ```

2. Update the version in `Cargo.toml`:
   ```bash
   vim Cargo.toml  # version = "3.35.0"
   ```

3. (Optional) Create release notes file:
   ```bash
   vim RELEASE_NOTES_v3.35.0.md
   ```

4. Commit and push your changes:
   ```bash
   git add .
   git commit -m "Prepare release v3.35.0"
   git push origin main
   ```

5. Wait for CI to pass (~5 minutes).

### **3. Trigger Release via GitHub Actions**

The release process is now fully automated via GitHub Actions.

1. Go to the [Release Pipeline workflow](https://github.com/surveilr/surveilr/actions/workflows/release-pipeline.yml).

2. Click "Run workflow".

3. Enter the version ( e.g `3.35.0`).

4. Click "Run workflow".

The GitHub Actions workflow will:
1. Build the Linux binary using Docker (same as manual `just build-release`).
2. Run regression tests using the exact binary being released.
3. **If tests pass**: Upload the Linux binary to `surveilr/packages` and create the release.
4. **If tests fail**: Block the release and report failures.
5. Automatically commit regression test results (TAP files) back to the repository.
6. Creating the release in `surveilr/packages` triggers automatic builds for:
   - macOS (`x86_64-apple-darwin`)
   - Windows (`x86_64-pc-windows-msvc`)

### **4. Monitor the Release**

1. Monitor the workflow progress in [GitHub Actions](https://github.com/surveilr/surveilr/actions).

2. Expected timeline:
   - Linux build: ~15-20 minutes
   - Regression tests: ~5-10 minutes
   - macOS/Windows builds (in packages repo): ~15-20 minutes (parallel)
   - **Total time**: ~35-40 minutes

3. Verify the release was created:
   - Go to: https://github.com/surveilr/packages/releases/tag/v3.35.0
   - Ensure all binaries are present:
     - ✅ Linux binary (`.tar.gz`)
     - ✅ macOS binary (`.zip`)
     - ✅ Windows binary (`.zip`)
     - ✅ Homebrew formula (`.rb`)

---


## **Testing the Release**

For every new release, all regression tests **MUST** pass before the release is created. The GitHub Actions workflow automatically runs comprehensive regression tests using the exact binary being released.

### **Automated Testing (via GitHub Actions)**

The release workflow automatically:
1. Builds the Linux binary.
2. Runs the complete regression test suite in `support/regression-tests/` using Deno.
3. Tests the exact binary that will be released (not a separate build).
4. **Blocks the release** if any tests fail.
5. Commits the test results (TAP files) to `support/qualityfolio/test-artifacts/results/`.

If tests fail during the workflow:
- The release will be blocked.
- Check the GitHub Actions logs for failure details.
- Fix the issues.
- Push your fixes to `main`.
- Re-trigger the release workflow.

### **Additional Manual Testing** (Optional but Recommended)

For every new release, you **SHOULD** also validate new features manually:

1. Additional `assurance` tests are located in the `www.surveilr.com` repo.
2. Developers **SHOULD** run tests on their local machines and freshly provisioned machines (use WSL for new Linux instances) for extra validation.

### **Manual Local Testing** (Optional)

If you want to test locally before triggering the release workflow:

1. Build the release binary locally:
   ```bash
   just build-release
   ```

2. Run regression tests with your local binary:
   ```bash
   deno test -A support/regression-tests/runner.ts
   ```

### **Adding New Test Cases**

When adding new features, you should add corresponding regression tests:

1. Add test cases in the `support/regression-tests/` directory:
   ```bash
   cd support/regression-tests
   ```

2. Create or update test files for your new features.

3. Run the tests locally to validate:
   ```bash
   deno test -A support/regression-tests/runner.ts
   ```

4. Commit the new tests with your feature code.

### **Cross-Platform Validation** (Post-Release)

After the release is complete, you may want to validate binaries across platforms:
- Download and test the binaries from the release page.
- Test on Windows, macOS, and Linux environments.
- Use WSL to provision fresh Linux instances for testing.

---

## **Troubleshooting**

### **Tests Fail During Workflow**
- Check the GitHub Actions logs for detailed error messages.
- Fix the failing tests locally.
- Push your fixes to `main`.
- Re-trigger the release workflow.

### **Build Fails**
- Check the compilation errors in the GitHub Actions logs.
- Test locally using: `just build-release`
- Fix issues and push to `main`.
- Re-trigger the release workflow.

### **Upload to packages Fails**
- **Error: "Bad credentials"** - The `GH_PAT` secret may be expired or missing.
- **Error: "Release already exists"** - The tag was already created. Delete it using:
  ```bash
  gh release delete v3.35.0 --repo surveilr/packages --yes
  gh api -X DELETE /repos/surveilr/packages/git/refs/tags/v3.35.0
  ```

### **macOS or Windows Binaries Missing**
- These builds run in the `surveilr/packages` repository after the Linux binary is uploaded.
- Check the build status: https://github.com/surveilr/packages/actions
- If builds failed, click "Re-run failed jobs" in the packages repo.

For more troubleshooting details, see [`docs/RELEASE_PIPELINE.md`](./docs/RELEASE_PIPELINE.md#troubleshooting).

---

## **Announcing the Release**

Once all binaries are built and the release is complete:

1. Visit the [releases page](https://github.com/surveilr/packages/releases) to view the created release.
2. Add release notes to the GitHub release:
   - If you created a `RELEASE_NOTES_v*.md` file, copy its contents.
   - Otherwise, add a summary of changes, new features, and bug fixes.
3. Share the release in the Discord [`#announcements`](https://discord.com/channels/1289045809559638087/1289047560203276321) channel:
   - Tag `@everyone`.
   - Provide a brief summary (3-4 lines) of the release.
   - Include the release link.

**Example Discord Announcement:**
```
@everyone 🎉 surveilr v3.35.0 is now available!

Download: https://github.com/surveilr/packages/releases/tag/v3.35.0

What's New:
- [Add highlights here]
```

---

## **Emergency Manual Release**

If the GitHub Actions pipeline is broken and you need to create a release urgently, you can use the legacy manual process:

1. Build the Linux binary locally:
   ```bash
   just build-release
   ```

2. Package the binary:
   ```bash
   VERSION="3.35.0"
   strip target/x86_64-unknown-linux-gnu/release/surveilr
   tar -czvf surveilr_${VERSION}_x86_64-unknown-linux-gnu.tar.gz \
     -C target/x86_64-unknown-linux-gnu/release \
     surveilr
   ```

3. Upload to packages repository using the upload script:
   ```bash
   export GH_TOKEN="<your-token>"
   deno run -A scripts/upload.ts ${VERSION} surveilr_${VERSION}_x86_64-unknown-linux-gnu.tar.gz
   ```

This creates the release and tag in `surveilr/packages`, which will trigger the macOS and Windows builds automatically.

**Note**: This should only be used in emergencies. The automated GitHub Actions workflow is the recommended approach.

---