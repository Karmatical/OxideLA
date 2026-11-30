# Assets

## Default textures

The "Default" texture pack is not stored in this repository or compiled into the
executable. On launch the client makes sure the data folder holds a copy:

- `<data folder>/assets/textures.zip` from https://os-mc.net/files/oxide/assets/textures.zip
- `<data folder>/assets/textures.json` from https://os-mc.net/files/oxide/assets/textures.json

`textures.json` records the bundle's provenance and its `bundle_sha256`; a cached zip
that matches it is used without any network access. To publish new default art, upload
a ZIP with PNGs at the same archive paths (for example `terrain.png`, `font/default.png`,
`gui/items.png`, and `mob/char.png`) plus a `textures.json` with its SHA-256. Terrain
must be square, 256–4096 pixels, with 16 by 16 tiles. Clients that already have a valid
copy keep it; delete `<data folder>/assets` to fetch the new one.

If the download fails, or the client was started with `--offline`, the title screen is
replaced by a missing-textures screen. It offers to open the texture pack folder and
continues as soon as a pack containing `terrain.png` is added. The screen draws with a
built-in font and buttons, so it needs no game art.

For testing without the default pack, use `--assets <ZIP, JAR, game folder, terrain.png>`
or select a texture pack. Partial overrides keep the default pack's images where they
have none. `--preview-colors` explicitly selects the diagnostic palette. Tests that
compare against the real textures are skipped until the default pack has been
downloaded once (run the client, or point `OXIDE_HOME` at a data folder that has it).

## Bundled texture packs

`texturepacks/` holds packs embedded in the executable by
`crates/oxide-client/src/assets/bundled_packs.rs`. They are always listed right after
Default in the Texture Packs screen, and selecting one copies it into the texture pack
folder. To add one, put its ZIP here, declare a `BundledPack` for it in `bundled_packs.rs`
and add it to `ALL`; only bundle packs whose authors allow redistribution.

- `texturepacks/legacypack.zip`: Legacypack 2026 (32x) by SpaceFrontier, redistributed
  with the author's permission (`redistribution.txt` in the archive). The missing-textures
  screen's "Use LegacyPack" button selects it, so the game can start with no connection.

## Other files

Release audio is packaged separately under `audio/resources` beside the executable.
The release packager adds 224 audited Oggs from the ignored local resource input,
without checking resource bytes into Git. RESOURCE_MANIFEST.json in the package
records all audio hashes and the embedded logo hash.

`oxide-logo.png` is the custom Oxide title artwork supplied by the user. It is
embedded separately, retains its source transparency, and is selected through
Options > Oxide Settings > Logo: Oxide PNG.

`title-splashes.txt` holds the title screen's splash lines.
