# Embedded textures

`textures.zip` is compiled into the executable with `include_bytes!` and contains
77 PNGs from the original Minecraft Beta 1.7.3 client. Texture files need not
accompany the executable; `textures.json` records their provenance and hashes.
No game classes or sounds are inside textures.zip. These are temporary
development assets; replace them with custom Oxide artwork before release.

Release audio is packaged separately under `audio/resources` beside the executable.
The release packager adds 224 audited Oggs from the ignored local resource input,
without checking resource bytes into Git. RESOURCE_MANIFEST.json in the package
records all audio hashes and the embedded texture/logo hashes.

To replace the built-in art, replace `textures.zip` with a ZIP containing PNGs at
the same archive paths (for example `terrain.png`, `font/default.png`,
`gui/items.png`, and `mob/char.png`), update `textures.json`, and rebuild. Terrain
must be square, 256–4096 pixels, with 16 by 16 tiles. Keep all renderer resource
paths listed in `textures.json`; the asset tests check their presence.

For testing without rebuilding, use `--assets <ZIP, JAR, game folder, terrain.png>`
or select a texture pack. Partial overrides retain embedded resources for missing
images. `--preview-colors` explicitly selects the diagnostic palette.

`oxide-logo.png` is the custom Oxide title artwork supplied by the user. It is
embedded separately, retains its source transparency, and is selected through
Options > Oxide Settings > Logo: Oxide PNG.
