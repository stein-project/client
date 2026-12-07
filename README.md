# Stein Client

The launcher for **original Minecraft 1.8.9** with the Stein Loader: lighter, with the official Stein mods, ready to
play. Few options on purpose — it comes set up.

**[Download SteinClient.exe](https://github.com/Stein-Project/client/releases/latest/download/SteinClient.exe)**, keep
it wherever you like (the desktop is a good place) and run it. Sign in with the Microsoft account that owns Minecraft:
Java Edition and click **Play**: the launcher downloads Minecraft 1.8.9 from Mojang, the Stein Loader, Java and the
official mods into `%APPDATA%\.steinclient`. Every time it opens, it checks for a new version of itself and updates
before starting.

**Original Minecraft only.** The game files come from Mojang, straight to your computer, and the game only starts once
an account that owns Minecraft: Java Edition is in the launcher. With one, you can also add offline nicknames for
singleplayer and servers without authentication. Nothing from Mojang is redistributed here.

> Stein is not an official Minecraft product. It is not approved by or associated with Mojang or Microsoft.

## Privacy

The Stein Client sends nothing about you anywhere. It talks only to the services it needs to work:

- **Microsoft, Xbox Live and Minecraft** (`login.live.com`, `xboxlive.com`, `minecraftservices.com`): signing in and
  confirming that the account owns the game. The sign-in token stays in Windows' own credential vault.
- **Mojang** (`mojang.com`, `minecraft.net`): Minecraft 1.8.9 itself.
- **GitHub** (`github.com`, `githubusercontent.com`, `stein-project.github.io`): the Stein Loader, Java, the official
  mods and the launcher's own updates, and the Stein registry, which says what is current (signed files, read with no
  information about you).
- **Third-party mod sources you add**: wherever their author hosts them (only after you confirm the warning).
- **Mojang's skin services** (`api.mojang.com`, `sessionserver.mojang.com`, `textures.minecraft.net`): the skin of
  each account, for the head shown next to it (the same public profile any server you join reads).

No analytics, no telemetry, no ads.

## Portable install

Put an empty file named `portable` next to `SteinClient.exe` and everything (game, Java, mods, worlds, settings) stays
in that folder instead of `%APPDATA%\.steinclient`. To keep it in a subfolder, write the path in the file, relative to
the executable's folder: `data\.steinclient` (an absolute path also works, but breaks when a USB stick gets another
drive letter). Accounts stay in `%APPDATA%\.steinauth` and the Credential Manager, so
the folder does not carry them to another computer.

## Uninstalling

Delete `SteinClient.exe` and the folder `%APPDATA%\.steinclient` (worlds, settings and mods live there: keep a copy of
your `saves` first if you want them). Saved Microsoft accounts are in `%APPDATA%\.steinauth` and in Windows' Credential
Manager (entries ending in `.SteinAuth`).

## Code signing policy

> Not in effect yet: `SteinClient.exe` is not signed today. Each release lists the SHA-256 of its files, and the
> launcher checks its own updates against them.

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

- **Committers and reviewers:** [X4vieer](https://github.com/brenoxavier)
- **Approvers:** [X4vieer](https://github.com/brenoxavier)

Only `SteinClient.exe` built by this repository's GitHub Actions workflow (`release.yml`) from its public source is
signed, and every signing request is approved by hand. Nothing built elsewhere, and no third-party file, is signed with
this certificate. What the launcher sends over the network is in [Privacy](#privacy); how to remove it is in
[Uninstalling](#uninstalling).

## Building

You need [Rust](https://rustup.rs) (stable) and [Node.js](https://nodejs.org) 20 or newer. The interface is built
first, because it goes inside the executable:

```sh
cd ui && npm ci && npm run build && cd ..
cargo build --release -p stein-client   # target/release/SteinClient.exe
cargo test --workspace                  # what the CI runs
tools/client.sh                         # the release build: build/client/SteinClient.exe and update.json
```

`tools/client.sh` is a bash script and needs `sha256sum`: on Windows, run it from Git Bash.

To work on the interface alone, `npm run dev` in `ui/` opens it in a browser with sample data (`ui/src/preview.ts`
lists the query parameters that pick a screen). `cargo run -p stein-core --bin stein-cli -- help` drives the core
from the command line, with no interface.

## Layout

| Path | What it is |
|---|---|
| `core/` | `stein-core`: folders, checked downloads, Minecraft 1.8.9 from Mojang, the Stein Loader release, mod sources, starting the game and the launcher's own updates |
| `auth/` | `stein-client-auth`: Microsoft account sign-in (device code → Xbox Live → Minecraft) with the refresh token in the system credential vault |
| `launcher/` | `SteinClient.exe`: the Tauri app and the commands the interface calls |
| `ui/` | the interface (React + Vite + TypeScript) and its design system (`ui/src/ds`) |
| `changelog/` | the release notes of each version |
| `tools/` | the release build (`client.sh`), the third-party notices (`notices.sh`) and the Windows icon (`MakeIco.java`) |

## Contributing

Bug reports, ideas and pull requests are welcome. Read the
[contributing guide](https://github.com/Stein-Project/.github/blob/main/CONTRIBUTING.md) first; your first pull
request asks you to sign the [CLA](https://github.com/Stein-Project/.github/blob/main/CLA.md). What is specific to the
launcher is in [CONTRIBUTING.md](https://github.com/Stein-Project/client/blob/main/CONTRIBUTING.md).

## Licence

Stein Client is licensed under the [Mozilla Public License 2.0](https://github.com/Stein-Project/client/blob/main/LICENSE). Third-party software and its licences are
in [NOTICE](https://github.com/Stein-Project/client/blob/main/NOTICE) and [THIRD-PARTY-NOTICES.txt](https://github.com/Stein-Project/client/blob/main/THIRD-PARTY-NOTICES.txt). The Stein name and logo are not covered by the licence: see the
[trademark policy](https://github.com/Stein-Project/.github/blob/main/TRADEMARK.md).

Created by [Breno Xavier](https://github.com/brenoxavier).
