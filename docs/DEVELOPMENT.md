# Pocket Replay development

A local Rust and WebAssembly player for older Game Maker games. Pocket Replay is a working name for this independent project. The catalogue comes from the [YoYo Games Archive](https://yygarchive.org/) and game files come from the corresponding Internet Archive download links.

## Local tools

Open **dist/Handheld.html** in Edge or Chrome to start [Falling in Style II](https://yygarchive.org/#game=129932) in the portrait player. This personal build includes the original file as data and starts offline. It is excluded from the source distribution. The full catalogue needs a network connection on first use.

Open **dist/index.html** to browse without a bundled game. Use the search field for a title, creator, tag, numeric game ID or archive link. Select a cover to play or select its title for details, including the archive link and the option to remove a cached game. Open file also works with a local EXE, GMK, GM81 or ZIP. After conversion, the regular player offers an editable project, a JSON inventory and a single HTML game export. The recovered project is reconstructed from shipped resources. Original IDE layout, eliminated resources and some project-only settings may be missing.

A recent browser with WebGPU and hardware acceleration is required. The local HTML files work without a helper server in the tested desktop Edge configuration. Use HTTPS or localhost if serving the site. Audio may wait for the first click or tap. Press / to search or use the arrow keys to move between covers. For an entry point in a hosted copy, append #game=129932, #play=129932 or #feed=129932 to the URL.

### Portrait player

- **Play feed** shuffles the entire catalogue online, including untested and previously failed games. Offline it uses only cached files. The feed avoids repeats until the pool cycles. Up goes forward and down goes back through history. Returning restarts the game. The arrows, mouse wheel and Page Up or Page Down are alternatives. Use the casing when a game requires dragging inside the screen. Hold Shift to send a wheel event to the game.
- **Keys** lets you add or remove buttons and restore the detected layout. The detector reads keyboard events, action arguments and common GML expressions. Computed inputs can be missed. The pad accepts diagonals and independent multi-touch presses. The screen maps taps to mouse input. The keyboard layout is stored per game.
- **Room & view** opens from the sliders icon below the screen. Fit shows the original view. Fill crops the edges. Zoom includes position controls. Expand uses additional vertical room space for a single compatible, unrotated camera. A game can use camera height in its own logic, so this option is experimental. Fit restores the original camera dimensions. Use the room selector to restart or jump. Some games depend on earlier setup and can fail after a jump. The restart arrow reloads the game from the beginning.

### Optional archive integration

The unpacked extension lives in **dist/extension**. To use it, open the Edge or Chrome extensions page, enable Developer mode and choose Load unpacked for that directory. Reload the archive and open a game. The add-on places **Play in Pocket Replay** beside Download. Closing the player returns to the game details. The add-on only targets https://yygarchive.org/ and depends on the archive's game dialog markup. The extension runs the player in a frame on the archive origin. Use the separate local Explorer for local files.

### Storage

Before download, covers use the title and description. On conversion, the player tries the first six rooms for a useful background, tile and sprite preview, then captures early rendered frames when available. The browser stores the catalogue, original archive bytes and previews in IndexedDB. Preferences and some game saves use local storage. A browser can evict data. Local files, hosted pages and the archive add-on may have separate storage.

The top 100 check downloaded about 1.25 GiB to **.work/corpus**. These files are test inputs and are excluded from the distributable player. To reuse them, open **Downloaded → Import tested games** in the Explorer and select the .bin files in that folder. The importer checks the archive ID and SHA-256 of each file and only adds games that passed the startup check and have no known failure in the longer checks. It creates room previews one at a time. Allow about 1.3 GiB plus previews for a full import. Stop import leaves already cached games available.

## Compatibility and limits

See [the per-game results](../COMPATIBILITY.md) for separate startup and gameplay checks. The gameplay replays use browser input and verify specific actions such as jumping, collecting items, changing rooms or driving. Select a title in Explorer to see which actions were verified. The checks cover those actions only. Full playthroughs and reliable save support remain unverified.

- Partial support for standard Game Maker 4.20, 5.0, 5.3, 6, 7, 8.0 and 8.1 Windows games, GM7 and GM8 projects, and ZIP containers. Legacy recovery targets GM8 projects. The reader can bring in GML scripts and constants from some extensions. Older runners, nonstandard packages and some extensions remain unreadable. Legacy character mappings and collision masks are approximate.
- Game Maker 4 and 5 support includes the older sprite frame selector, automatic timeline playback, sprite fonts, simple filled shapes and per-channel fades. The browser approximates legacy PCM playback rates, polygon fills and display adjustments. A game that requests fullscreen still uses the browser canvas. Legacy `pr_classic_*` fields require Pocket Replay.
- For projects that default uninitialised variables to zero, the browser also returns zero when reading a missing object instance. This compatibility fallback may alter behaviour in some Game Maker 8 games. The player translates some older GML syntax, graphics calls and sound library functions for the browser. It never loads native DLLs. Some FMOD and SuperSound commands use browser audio, with limited support for loop points and no tracker pattern playback. Audio or events timed to the music may be missing. Windows screen capture and arbitrary native physics libraries are unavailable.
- The player supports virtual mouse recentering for camera controls. Click the game to request pointer lock and press Escape to release the pointer. Some older text animations are shown as Continue prompts. Scripts stuck in a long loop can time out.
- Offline practice support does not connect to game servers. The point and rail physics used for Coaster Rider are an approximation. Some sound effects use fixed pitch. The legacy timer adapter uses a millisecond clock.
- Some games require native DLLs, external data, online services, fonts, MIDI or renderer behaviour the browser cannot provide. A file can be recoverable even if it fails to play. Files and expanded ZIP data are limited to 128 MiB. Certain compressed resources can use much more runtime memory.
- The converter parses executable data in a worker. It does not launch the Windows program. The player interprets game logic in the browser and can access its virtual save files. A badly behaved game can hang a tab. Only open games you trust and respect the authors' rights when exporting or sharing.
- Input, swiping, offline cache, camera changes, room switching and layout checks used desktop Edge with emulated touch and portrait viewports. Physical phones and the original Windows Game Maker editor have not been tested.

## Build from PowerShell

Run from the workspace root. Use Rust with the wasm32-unknown-unknown target, wasm-bindgen-cli 0.2.130 and Python 3.10 or newer. The build fetches locked Cargo dependencies. No npm runtime is required.

~~~powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
python -X utf8 build.py
~~~

For the local personal build, the demo option also requires the cached catalogue at .work/games.json from the archive check.

~~~powershell
$env:GM_EXE = (Join-Path $HOME 'Downloads\Falling_in_style_II.exe')
cargo run --locked --release -p recover -- "$env:GM_EXE" output
python -X utf8 build.py --project output/Falling_in_style_II.gmk --demo "$env:GM_EXE"
~~~

## Tests

Run `python -X utf8 tests/site.py --record` after the website build to exercise the real download path, offline reload and handheld controls. It refreshes the three README screenshots. Use `--url https://samg-coder.github.io/PocketReplay/` without the recording flag for a live check.


The live browser checks use Python Playwright and installed Edge in disposable profiles. The archive test temporarily enables the add-on only in that test profile. The compatibility sweep downloads up to 100 files if they are not already cached. Its log is append-only. The report uses the last result for each rank. After populating the test cache, run `python -X utf8 tests/gameplay.py 1 3 9` for selected gameplay checks or omit the numbers to run all defined routes. Use `python -X utf8 tests/frames.py` with a command like `1 load 41 140` to step through frames, or `python -X utf8 tests/play.py 1` to interact with the game by rank. The harness observes the game without changing room or instance state directly. Replay timing can vary with system load.

~~~powershell
python -m pip install playwright
python -X utf8 tests/compat.py --limit 100 --log final.jsonl
python -X utf8 tests/compat.py --ids 14296 72097 39115 49250 163818 63494 --sample-ms 10000 --log extended.jsonl
python -X utf8 tests/compat.py --ids 2200 58662 --sample-ms 6000 --log extended.jsonl
python -X utf8 tests/compat.py --ids 43778 7108 183083 58662 641 150270 --sample-ms 6000 --continue-prompts --log prompts.jsonl
python -X utf8 tests/gameplay.py
python -X utf8 tests/report.py
python -X utf8 build.py --skip-build --project output/Falling_in_style_II.gmk --demo "$env:GM_EXE"
python -X utf8 tests/browser.py --record
python -X utf8 tests/browser.py --fixtures "$env:GM_EXE" --record
python -X utf8 tests/archive.py
$env:GM_BROWSER_PROJECT = (Resolve-Path .work/browser.gmk).Path
cargo test --locked --workspace --release -- --include-ignored
~~~

## Implementation and credits

- **recover** reads GM8 executables with [OpenGMK](https://github.com/OpenGMK/OpenGMK). The project writer, collision and zlib modules are adapted from OpenGMK. See [GPL version 2](../licenses/OpenGMK.md). This workspace adds Game Maker 4.20, 5.0, 5.3, 6 and 7 readers, ZIP handling, a project report and a room preview renderer.
- **player** uses the [Instance](https://github.com/groverburger/instance) runtime and project format under its [MIT licence](../licenses/Instance.txt). For browser builds, build.py applies compatibility changes to copies of the pinned interpreter and runtime under `target/browser-gml`, `target/browser-audio` and `target/browser-runner`. The Rust backend submits 2D and 3D geometry to WebGPU using the WGSL pipelines in `web/gpu.js`. Some surface operations use CPU rendering. Included data files are mounted in memory at startup. Later changes to game files can be persisted in browser storage. Game logic runs in the GML runtime.
- **web** contains the Explorer, touch controls, archive adapter, worker and single-game HTML templates. **build.py** assembles the browser files. The general Explorer and extension include no archive game binaries. Keep the personal edition, generated project, test downloads and game-specific exports private unless you have the appropriate rights.
