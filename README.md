# Durian Drop

Durian Drop is a tropical fruit merging game built in Rust with Bevy 0.19.1. Run `cargo run --locked` for desktop or follow the [WebAssembly build instructions](#webassembly) for the browser. The 720 × 720 window uses logical pixels, so Retina screenshots can measure 1440 × 1440.

## Play

Pick Play Game, then Classic for an untimed first round. Aim with the mouse and click to drop. On the keyboard, move with the arrow keys or A and D, then press Space or Enter. Escape pauses or goes back. R immediately restarts the round. Navigate menus with the arrows and Enter.

On a controller use the directional pad for menus, the left stick or directional pad to aim, the bottom face button to drop, the right face button to go back and the top face button to restart. Start pauses.

Keep the pile below the rim. The red warning gives you a moment to make a rescue merge. Consecutive merges within 0.78 seconds multiply the points up to five times. Two matching fruits produce the next fruit in this order.

Water Apple → Lychee → Snake Fruit → Passion Fruit → Starfruit → Mangosteen → Dragon Fruit → Mango → Papaya → Jackfruit → Durian

Two Durians clear together. This wins Double Durian, which has a wider tank. Time Attack lasts 60 seconds. Daily Challenge starts with a layout and drop sequence seeded by the UTC date.

## Collision shapes

Each fruit uses one or more overlapping circles fitted to its body. The circles rotate with the sprite. Stems, fine hairs and the crown can overlap without triggering a merge. The guide predicts first contact with a stationary pile before rolling. Drop Practice clears the pile on each drop.

The visual checks also write `contacts.png`, which outlines the eleven shapes in turquoise.

## Scores and settings

The leaderboard compares your personal best with six fixed reference opponents. Daily uses UTC, weekly covers the last seven UTC dates and all-time covers all finished rounds. Scores from all modes share a local file at `~/Library/Application Support/Durian Drop/scores.txt`. Refresh reloads the file. There is no network service. Sound, animation and guide preferences are saved in `settings.txt` next to your local scores.

## Source

Use Rust 1.97 or a compatible stable toolchain. Run `cargo run --locked` in this directory for a development build, or `cargo test --locked` to run the gameplay and animation tests. Allow several GB of build space. Bevy 0.19.1 embeds the provided reference PNGs and Fira Sans Bold at compile time. The font license is in art. Packaged builds are excluded from this repository.

To reproduce the visual checks, launch the executable from a scratch directory with `DURIAN_REVIEW=1`. This stages sample scenes, writes check0.png through check8.png and mascot.png in the working directory and quits.

Set `DURIAN_REVIEW=motion` to capture the release, fall and merge poses at fixed intervals. The Animation switch controls the logo motion, wing flaps, falling expressions and extra sparkles.

## Character art

Open How to Play and choose Fruit Roster for the full supplied illustration. The full roster, all eleven fruit sprites, and Cloud Dropper come from `art/revised.png`. Each animated glove has three fingers and one thumb. The game layers blink, drop and celebration expressions over the artwork.

Set `DURIAN_REVIEW=blink` to capture each title character blinking separately.

Set `DURIAN_REVIEW=hands` to check the cloud holding, releasing and catching fruit at different aim positions.

## Cloud Dropper techniques

Select **Play Game → Drop Practice** to try each technique. Practice starts with Starfruit. Use Up or Down, the controller D-pad or the fruit wheel to pick another fruit. Aim and drop as usual. Practice clears the previous fruit when you drop again and does not save scores.

In scored play, the five starting fruits include Starfruit. Classic, Double Durian and Time Attack occasionally offer larger fruit up to the highest tier you have merged in that round. Daily Challenge uses the same daily seed and five starting tiers for everyone.

The cloud claps when Water Apple lands and blows a kiss when Lychee lands. Snake Fruit slides from the fingertips and gets a fist pump on touchdown. The cloud cradles Passion Fruit with both hands, then makes binoculars with its gloves when the fruit lands. It tosses Starfruit above its head, watches it fall past its face, then raises both gloves when it lands. Mangosteen rolls off both palms. When it lands, the cloud brushes off its shoulder and gives a thumbs-up. After pushing Dragon Fruit down with both palms, the cloud tucks its gloves under its cheek for a nap. Mango slips from the two-handed cradle, and the cloud celebrates its landing with a series of fist pumps. The cloud releases Papaya with both hands, wipes its brow on landing and gives a thumbs-up. Jackfruit turns as it falls. The cloud pants, slumps and rests on its folded gloves after touchdown. It wears quilted mitts for Durian. The glowing rings mark the projected landing area before any rolling or merges.

Set `DURIAN_REVIEW=poses` when launching from a scratch directory to capture hold and release images for all eleven techniques and the Starfruit apex.

## WebAssembly

After building, open Durian-Drop.html directly in a modern browser with WebGL 2 and gzip DecompressionStream support. The offline version embeds the game and art. The first load can take a few seconds. For hosting, extract Durian-Drop-1.0.26-Web.zip into a single folder on a static web server. Serve index.html, cursor.svg, durian-drop-share.png, wordmark.png, durian.png, durian_drop.js and durian_drop_bg.wasm together, with the WASM MIME type application/wasm. Enable HTTP compression for faster loading.

Aim with the mouse and click to drop, or drag on the canvas and release. Keyboard controls match the Mac build. The web build uses keyboard, mouse and touch. Browser storage keeps settings and local scores for each origin when available. Local file storage behavior depends on the browser. Mac scores do not transfer automatically.

To rebuild the web packages, install the wasm32-unknown-unknown Rust target, wasm-bindgen-cli 0.2.129, Node.js and zip. Run ./web/build.sh in this directory. Set WASM_BINDGEN to a custom binary location if needed. The build writes the hosted folder, hosting ZIP and offline HTML to the parent directory.

To prepare GitHub Pages after building, run `node web/pack.mjs ../durian-pages` with the Pages branch checked out in that directory. Its HTML contains the sharing metadata and loads the embedded game from game.js. For another domain, update the canonical link and absolute social preview URLs in web/index.html before building.
