# Oxide v1.1.1

## What's new?

- **Emotes:** Hold **B** for the emote wheel, move the mouse to pick an emote and let go to play it. Ten are built in: Wave, Clap, Bow, Shrug, Facepalm, Sit, Tip hat, Dance, Rat Dance and Scuba. The first page holds the emotes you use most; scroll to turn the page and drag an emote onto another slot to move it.
- **Emotes in multiplayer:** Other Oxide players see your emotes, custom ones included, on servers that run the HydraProtocol plugin.
- **Custom emotes:** Emote `.json` files placed in the `emotes` folder of the game's data folder appear on the wheel, Emotecraft's files included. An emote can bring its own Blockbench models, such as a hat or a chair.
- **Emote editor:** Builds made from source without `--release` include an editor for making emotes, with a timeline, undo and custom models. It imports `.fbx` and `.glb` animations and refits them to the player; Unreal, Mixamo, Sketchfab, 3ds Max Biped and Blender-style skeletons are recognised. It is not part of these downloads.
- **Legacypack:** Legacypack by nSpace is built in and listed after Default on the Texture Packs screen.
- **Screenshot messages:** **F2** now reports the saved screenshot in chat. With chat open, click the file name to open the screenshots folder.
- **Mouse sensitivity:** The Sensitivity slider now matches Beta 1.7.3's mouse look exactly. Your saved setting is kept.
- **Smaller downloads:** The packages no longer include textures or sounds. The default textures (about 450 KB) and the sounds, music and records (about 26 MB) are downloaded once on first launch, and sounds play as they arrive. Sounds from an existing Minecraft installation are still used when found.
- **Playing without a connection:** If the default textures cannot be downloaded, a new screen offers the built-in Legacypack or your own texture pack instead. `--offline` stops the game downloading textures or sounds.

## Bug fixes

- Fixed the compass and clock ignoring the selected texture pack. Both now use the pack's own art, at full detail with HD packs.
- Fixed letters spaced too far apart with texture pack fonts that pad their glyphs.
- Fixed texture pack icons losing detail at higher GUI scales.
- Fixed washed-out HowManyItems recipe backgrounds with texture packs that leave their slots transparent.
- Fixed the grass block item ignoring the texture pack's grass colour.
- Fixed grass digging particles showing the block's side instead of dirt.
- Fixed singleplayer caves that open onto a cliff or sit under an overhang staying black until a nearby block changed, and light stopping at chunk borders.

## Notes

- First launch needs an internet connection to fetch the default textures and sounds. Without one, choose Legacypack or add a texture pack; the game is silent until sounds are found or downloaded.
- Existing worlds, settings and texture packs are kept.
