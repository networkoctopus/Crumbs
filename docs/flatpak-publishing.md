# Flatpak publishing

Crumbs can be built by GitHub Actions as a Flatpak and exported into the shared
`networkoctopus` OSTree Flatpak repository. Crumbs is one app published by that
repository; the repository identity is not app-specific.

## One-time GitHub setup

1. Create the shared Flatpak repository.

   Create a GitHub repository at `networkoctopus/flatpak`. In that repository,
   enable GitHub Pages with source **Deploy from a branch**, branch `gh-pages`,
   and folder `/ (root)`.

   The published remote URL is:

   ```text
   https://networkoctopus.github.io/flatpak/
   ```

2. Create a dedicated Flatpak signing key.

   Use a key that is only for signing this Flatpak repository. A no-passphrase
   key is simplest for CI because the private key is already protected by GitHub
   Actions secrets.

   ```bash
   gpg --quick-generate-key "networkoctopus Flatpaks <flatpak@networkoctopus.com>" ed25519 sign 2y
   gpg --list-secret-keys --keyid-format=long "networkoctopus Flatpaks"
   ```

   Copy the long key ID or fingerprint from the `sec` line.

3. Add the publishing token and signing key to GitHub Actions secrets.

   Create a fine-grained GitHub token that can write contents to the
   `networkoctopus/flatpak` repository, then add it as this Crumbs repository
   secret:

   ```text
   FLATPAK_PUBLISH_TOKEN
   ```

   Then add the signing key secrets.

   ```bash
   gpg --armor --export-secret-keys YOUR_KEY_ID > networkoctopus-flatpak-private.asc
   gh secret set FLATPAK_GPG_PRIVATE_KEY < networkoctopus-flatpak-private.asc
   gh secret set FLATPAK_GPG_KEY_ID --body YOUR_KEY_ID
   ```

   If the key has a passphrase, also add it as `FLATPAK_GPG_PASSPHRASE`. This
   is optional for a no-passphrase CI signing key.

   Keep an offline backup of the private key. Delete
   `networkoctopus-flatpak-private.asc` from your working directory after adding
   the secret.

4. Push to `main`.

   The `Flatpak` workflow will build native `x86_64` and `aarch64` versions from
   the same manifest, verify both binaries, combine and sign their architecture
   repositories, upload build artifacts, and deploy the combined repository to
   GitHub Pages.

## Stable and testing channels

The two channels intentionally use different application IDs:

| Git branch | Flatpak application ID | Published location |
| --- | --- | --- |
| `main` | `io.github.networkoctopus.Crumbs` | repository root |
| `testing` | `io.github.networkoctopus.Crumbs.Devel` | `testing/` |

Using the conventional `.Devel` suffix keeps the development build's Flatpak
data, configuration, secret-store entries, desktop file, icon, and D-Bus
application identity separate from production. Both builds can therefore be
installed and run at the same time.

A practical development flow is:

1. Make and commit changes on a feature branch.
2. Merge the feature branch into the long-lived `testing` branch and push it.
3. Let GitHub Actions build, verify, sign, and publish both architectures.
4. Test `Crumbs (Development)` on client machines.
5. Open a pull request from `testing` to `main` when the accumulated changes
   are ready for production.

Keep `testing` up to date with changes made directly to `main`, such as
automated Proxmox Backup Client updates, before promoting it.

## Installing from the GitHub Pages Flatpak repo

After the first successful signed deployment, install the remote with:

```bash
flatpak remote-add --user networkoctopus https://networkoctopus.github.io/flatpak/networkoctopus.flatpakrepo
flatpak install --user networkoctopus io.github.networkoctopus.Crumbs
flatpak run io.github.networkoctopus.Crumbs
```

If you previously used the app-specific `crumbs` remote, remove it after
switching:

```bash
flatpak remote-delete --user crumbs
```

Update later with:

```bash
flatpak update --user io.github.networkoctopus.Crumbs
```

## Installing the testing build alongside production

Add the testing repository and install its separate application ID:

```bash
flatpak remote-add --user --if-not-exists networkoctopus-testing \
  https://networkoctopus.github.io/flatpak/testing/networkoctopus.flatpakrepo
flatpak install --user networkoctopus-testing io.github.networkoctopus.Crumbs.Devel
flatpak run io.github.networkoctopus.Crumbs.Devel
```

Testing updates arrive through the normal Flatpak update mechanism:

```bash
flatpak update --user io.github.networkoctopus.Crumbs.Devel
```

The testing remote is updated only from the `testing` Git branch. Pull requests
also build `.Devel` bundles as downloadable Actions artifacts, but do not
publish them to the testing remote.

## Publishing more networkoctopus apps

The repository descriptor deliberately identifies the publisher and channel,
not Crumbs. Another networkoctopus application can therefore use the same
stable and testing remotes and the same repository signing key.

Each application publisher must import only its own `app/` and extension refs
into the existing OSTree repository, then run `flatpak build-update-repo` to
regenerate shared summary and AppStream metadata. It must not replace the
repository directory with `rsync --delete` or a similar whole-directory copy.
The Crumbs workflow follows this rule and preserves refs belonging to other
applications.

Git rejects a publish if another application updates `gh-pages` after the
workflow cloned it. This is intentional: rerun the rejected job so it imports
its refs on top of the newer repository rather than force-pushing over the
other application's update. If publishing becomes frequent enough for these
collisions to be common, move the final import/sign/push step into a single
workflow owned by `networkoctopus/flatpak` and have application repositories
submit their build artifacts to it.

## Local unsigned artifacts

Pull requests and runs without signing secrets still build an unsigned combined
Flatpak repository artifact and separate `x86_64` and `aarch64` `.flatpak`
bundles. Those artifacts are useful for CI validation. The public production
remote is deployed only from `main`, and the public testing remote only from
`testing`, when the GPG key secrets are present.

## Current caveat

The manifest currently allows Cargo network access during the Flatpak build.
That is acceptable for this GitHub-hosted development repository, but a future
Flathub submission should replace it with generated offline Cargo sources.
