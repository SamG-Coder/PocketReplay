# Third-party software

Pocket Replay builds two separate WebAssembly programs. The recovery worker reads game data and produces a project. The player loads that project in a browser frame. Each has its own entry point and dependency graph.

| Component | Source and terms | Use in Pocket Replay |
| --- | --- | --- |
| OpenGMK | [Pinned source](https://github.com/OpenGMK/OpenGMK/tree/c91afa77fee7e1b81cd3c21abc1dcbd4bdb8d025) · [GPL-2.0-only](licenses/OpenGMK.md) | The OpenGMK Project Developers' gm8exe reads GM8 executables. The recovery crate adapts gm8decompiler's project writer, collision and compression modules. The worker and recovery crate are available under GPL version 2 only. |
| Instance | [Pinned source](https://github.com/groverburger/instance/tree/cac87f1f4b166e07b729c181c96f1b4e0888df97) · [MIT](licenses/Instance.txt) | Project format, GML interpreter, renderer interface, audio and runner. The build applies browser compatibility changes to local copies of the pinned code. |
| Liberation Sans | [SIL Open Font License 1.1](licenses/LiberationSans.txt) | The runner embeds the unmodified Regular and Bold fonts. |
| Symphonia | [Source](https://github.com/pdeljanov/Symphonia/tree/6d533f26150953a882a6a111ebd13f0abf7129d5) · [MPL-2.0](licenses/MPL-2.0.txt) | Unmodified audio decoders in the player. The corresponding crate sources are available in the site's source archive. |

The [licences page](https://samg-coder.github.io/PocketReplay/notices.txt) gives the locked package versions, declared licences and notices. For MIT or Apache dual-licensed dependencies the recovery build uses the MIT option. The ZIP reader uses flate2 without Zopfli. The Apache-licensed CPAL audio library belongs to the separate player.

The [source archive](https://samg-coder.github.io/PocketReplay/source.zip) is generated alongside each deployment. It contains the Pocket Replay sources and build scripts, locked manifests, upstream Rust source packages and browser patches. Registry files ending in `.crate` are gzip-compressed tar archives. Use the commands in the README to build from source. Cargo retrieves the versions pinned in Cargo.lock.

The catalogue and games come from the [YoYo Games Archive](https://yygarchive.org/) and Internet Archive. They remain the work of their respective creators. Pocket Replay is independent. No game executables, recovered projects or downloaded game packs are distributed with this site.
