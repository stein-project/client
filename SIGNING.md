# Signing the Stein Client

`SteinClient.exe` is signed by [SignPath Foundation](https://signpath.org) through
[SignPath.io](https://about.signpath.io), free for open source projects. The certificate is issued to SignPath
Foundation, which shows as the publisher in Windows. The policy the project follows is the
[Code signing policy](README.md#code-signing-policy) in the README and on the site.

## What is already in place

- **Build:** only `release.yml` on GitHub Actions builds the signed executable, from this public repository.
- **Signing step:** `release.yml` uploads the unsigned executable, sends it to SignPath, waits for the manual approval
  and puts the signed file in the release (with its sha256 in `update.json`). It turns on by itself once the secret and
  variable below exist; without them, releases go out unsigned as before.
- **Artifact configuration:** [`.signpath/artifact-configuration.xml`](.signpath/artifact-configuration.xml) signs only
  `SteinClient.exe` whose product name is "Stein Client" and whose product and file versions are the release's
  (`Cargo.toml`, written into the executable by Tauri). The workflow passes that version as the `version` parameter.
- **Privacy and uninstalling:** in the README; the launcher sends no analytics or telemetry, and talks only to the
  services listed there.

## Applying (once)

1. Turn on two-factor authentication on GitHub for everyone with write access to `stein-project/client` (SignPath
   checks it, and asks for it on the SignPath account too).
2. Apply at <https://signpath.org/apply.html> with:
   - project: Stein Client, <https://github.com/stein-project/client>, license MPL-2.0;
   - home and download page: <https://stein-project.github.io> (the Stein Client page has the download, the
     description and the "Code signing policy" link);
   - what is signed: `SteinClient.exe`, built by GitHub Actions (`release.yml`).
3. Wait for SignPath to approve the project and create the organization.

## Setting up SignPath (after the approval)

1. **Project** with the slug `client`, linked to the GitHub repository, with GitHub Actions as its trusted build system.
2. **Artifact configuration:** paste `.signpath/artifact-configuration.xml` and make it the project's default.
3. **Signing policies:** `test-signing` (test certificate, for the dry runs started by hand) and `release-signing`
   (SignPath Foundation's certificate, for tags), both with manual approval by the approvers named in the policy.
4. **API token:** a CI user with submitter rights on both policies; create its token.
5. **In this repository** (Settings > Secrets and variables > Actions):
   - secret `SIGNPATH_API_TOKEN`: the token;
   - variable `SIGNPATH_ORGANIZATION_ID`: the organization's id;
   - variable `SIGNPATH_PROJECT_SLUG` only if the project's slug is not `client`.
6. Run `release.yml` by hand (a dry run): it should stop waiting for the approval of a `test-signing` request, and
   come back signed with the test certificate. Then remove the "Not in effect yet" note from the README's policy.

Every release then waits for an approver to approve its signing request in SignPath (up to 45 minutes) before it is
published.
