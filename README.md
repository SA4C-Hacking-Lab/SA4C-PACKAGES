# SA4C-PACKAGES

Builds the native runtime for SA4C-TERMINAL (package name `com.sa4c.liton`): the bootstrap, `.deb` packages and the `sa` tools.

| Path | What it does |
|---|---|
| `.github/workflows/build-packages.yml` | **Active path.** Builds the bootstrap and packages, publishes release `apt-aarch64` (`bootstrap-aarch64.zip` + `bootstrap-manifest.json`) that the app's APK build downloads |
| `.github/workflows/repair-bootstrap-manifest.yml` | Manual: regenerates the manifest of an existing bootstrap |
| `.github/workflows/distro-build.yml` + `distro/` | Signed apt repository system (`sa-core`, `sa-editor`, keyring). Manual only; publishes to the SA4C-REPO repository |
| `legacy/sa4c-distro/` | Old copies of public key files, kept for reference |

## First run
1. Open Actions > "Build SA4C native runtime packages" > the first run starts automatically after the upload (several hours, free on public repos).
2. When it finishes, the release `apt-aarch64` exists. Then run "Build SA4C-TERMINAL APK" in the SA4C-TERMINAL repository.

## Optional secrets
- `APP_DISPATCH_TOKEN`: fine-grained token with Actions read/write on SA4C-TERMINAL, to start the APK build automatically after the bootstrap.
- `REPO_PUSH_TOKEN`: fine-grained token with Contents read/write on SA4C-REPO, only for `distro-build`.
- `GPG_PRIVATE_KEY`, `GPG_KEY_ID`, `BOOTSTRAP_EC_PRIVATE_KEY`: real signing keys. Without them `distro-build` generates temporary dev keys and commits them here, which is not secure. Do not use the signed repo for real users before setting these.
