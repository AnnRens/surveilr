
## How to Publish a New Release for `surveilr`

1. Compile a comprehensive list of new features, bug fixes, enhancements, and detailed instructions for usage.
2. Run `just test-regression` to run all regression tests to make sure nothing broke.
3. Bump the version.
4. Run `just help-markdown` to generate CLI docs.
5. Run `just tbls` to update models.
6. Push these updates.
7. Since Docker is used to create the initial release for Linux systems, before the rest are triggered, a Linux machine is needed to initiate it. Note: It won't work on WSL. 
8. SSH into the provided FCR server (ask Rinshad or Niba for access).
9. `cd` into the folder which is most likely at `resource-surveillance`.
10. Set your github token to the environment variable, by: `export GH_TOKEN="<TOKEN>"`
11. Run `deno run -A scripts/releasectl.ts <the new version which is also GH_TAG>`. This scripts triggers the release and uploads the binary to the releases repo.
12. Head over to the releases page in releases.opfolio.com to edit and add content to the newly created release.
13.  Add any necessary documentation and examples to docs.opsfolio.com