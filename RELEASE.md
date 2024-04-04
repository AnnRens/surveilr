
## How to Publish a New Release for `surveilr`

1. Compile a comprehensive list of new features, bug fixes, enhancements, and detailed instructions for usage.
2. Run `just test-regression` to run all regression tests to make sure nothing broke.
3. Bump the version.
4. Run `just help-markdown` to generate CLI docs.
5. Set your github token to the environment variable, by: `export GH_TOKEN="<TOKEN>"`
6. Set a new tag by creating an anvironment variable using the bumped version number: `export GH_TAG="<NEW_VERSION_NUMBER>"`.
7. Run `just release` to create the release for linux.
8. Using the tag created in the earlier step, run `git tag <TAG_NUMBER>` and then `git push origin <TAC_NUMBER>`. This will trigger the release for macos and upload the artifact to releases.opsfolio.com. This step is dependent on the earlier step passing. 
9. Head over to the releases page in releases.opfolio.com to edit and add content to the newly created release.
10. Add any necessary documentation and examples to docs.opsfolio.com