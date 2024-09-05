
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
10. Run `deno -A scripts/releasectl.ts`. This scripts triggers the release and uploads the binary to the releases repo.
11. Head over to the releases page in releases.opfolio.com to edit and add content to the newly created release.
12.  Add any necessary documentation and examples to docs.opsfolio.com
<!-- 10. Run `sudo rm -rf releases/*` to delete any previously created release, if present.
1.  Set your github token to the environment variable, by: `export GH_TOKEN="<TOKEN>"`
2.  Set a new tag by creating an anvironment variable using the bumped version number: `export GH_TAG="<NEW_VERSION_NUMBER>"`.
3.  Install [`just`](https://github.com/casey/just?tab=readme-ov-file#installation) or `sudo apt install just`.
4.  Run `sudo just release` to create the release for linux. This will trigger the release for other platforms.
    - In the case that the enviroment variables, `GH_TOKEN` and `GH_TAG` aren't picked up by `sudo`, run: `sudo --preserve-env=GH_TOKEN,GH_TAG just release` -->