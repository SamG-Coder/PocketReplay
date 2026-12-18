# Pocket Replay

[**Play in your browser**](https://samg-coder.github.io/PocketReplay/) · [Play Falling in Style II](https://samg-coder.github.io/PocketReplay/#play=129932) · [Random game](https://samg-coder.github.io/PocketReplay/#feed) · [Compatibility](COMPATIBILITY.md)

Pocket Replay is an independent browser player for classic Game Maker games from the [YoYo Games Archive](https://yygarchive.org/). Pick a cover to download the original file from Internet Archive. Rust and WebAssembly read the game data locally and run the game with WebGPU. The Windows executable stays closed.

![Pocket Replay explorer with search and game shelves](docs/screenshots/explore.png)

## Play

- **Explore** searches by game, creator, tag, number or archive URL. Pick a title for details or select the cover to play.
- **Play feed** shuffles the entire archive, including untested games and previous failures. Swipe up for the next game or down to go back. The arrows, mouse wheel and Page Up or Page Down work too.
- **Downloaded** keeps games and their previews in this browser. Reopen a game offline after the page and game have been cached. Removing browser data also removes the copies.
- **Controls** adapt to detected inputs. Edit the keys or open the view controls to fit, crop or zoom the game.

<p>
  <img src="docs/screenshots/play.png" alt="Playing Falling in Style II using the touch controls" width="320">
  <img src="docs/screenshots/view.png" alt="Room selection and camera controls" width="320">
</p>

## Alpha compatibility

Use a current WebGPU browser with hardware acceleration. The checks used desktop Edge, including an emulated touch viewport. The download and expanded ZIP limit is 128 MiB. Some games depend on Windows DLLs, missing files or online services. Graphics, audio, timing, physics and saves can differ from the original. Only open games you trust.

In the [top 100 by downloads](COMPATIBILITY.md), 99 projects reached a WebGPU frame and 97 passed a specific input replay. The report describes what was checked in each game. Complete playthroughs remain unverified.

If a game fails, choose **Report issue** in the player or [open an issue](https://github.com/SamG-Coder/PocketReplay/issues/new). Include the archive link, browser, device and what happened. Please leave out game files and personal data.

## Build the website

Use Rust 1.95.0, Python 3.11 or newer and wasm-bindgen CLI 0.2.130. Run these commands at the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
python -X utf8 build.py --site
python -m http.server 8000 --bind 127.0.0.1 --directory dist/site
```

Open [localhost](http://127.0.0.1:8000/). The [Pages workflow](.github/workflows/pages.yml) builds from the locked sources and deploys only `dist/site`. See [development and tests](docs/DEVELOPMENT.md) for the separate local tools.

## Credits and licences

[OpenGMK](https://github.com/OpenGMK/OpenGMK) powers GM8 recovery. [Instance](https://github.com/groverburger/instance) supplies the project format, interpreter and runtime. See [component licences](LICENSE), [third-party notices](THIRD_PARTY.md) and the [corresponding source](https://samg-coder.github.io/PocketReplay/source.zip). The site ships without game files. Games and artwork belong to their respective creators. Pocket Replay is unaffiliated with the archive and Game Maker.
