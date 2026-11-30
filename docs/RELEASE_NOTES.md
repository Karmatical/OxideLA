# Oxide v1.1.0

## What's new?

- **Alpha 1.2.6 and Beta 1.1_02 servers:** Oxide now joins Alpha 1.2.6 and Beta 1.1_02 servers as well as Beta 1.7.3. Add and Edit Server let you pick the version, Auto detects it, and F3 names the version of the server you joined.
- **HowManyItems and SinglePlayerCommands:** Both mods are built in. Press **O** for the item list and **R** / **U** for recipes and uses.
- **Game controllers:** Play with a controller on Windows, Linux and macOS. Stick walking is analog and the buttons follow your own key bindings. Linux is untested.
- **OpenGL renderer:** Added an OpenGL backend for Windows and Linux alongside DX12, Vulkan and Metal. The Renderer button only offers backends your build supports.
- **Performance:** Greedy meshing, octree culling and shared terrain buffers cut triangle counts, upload sizes and draw setup. Chunk workers, lighting, water sorting and sun and moon rendering are faster, memory use stays bounded, and frame-time spikes on Vulkan and in singleplayer are reduced. Multiplayer block updates appear sooner.
- **Performance settings:** Reworked Performance menu with a description of each control and its effect on FPS, plus an optional performance panel and CPU / GPU details in F3.
- **Multiplayer Settings:** New menu with chat and player appearance controls, including chat scale.
- **Brightness and zoom:** Added a Moody-to-Bright brightness slider and a camera zoom key (**Left Ctrl**).
- **Minimap:** Corrected map colours and adjusted the layout, plus rebindable minimap keys.
- **Credits:** Added a credits page under **Options → Oxide Settings → Credits**.
- **Birthday splashes:** The title screen shows birthday splashes on 6 and 9 December.
- **Web build:** Oxide can now be built for WebAssembly and WebGPU with touch controls. It is built from source and is not part of these downloads.

## Bug fixes

- Fixed trapdoors, wooden doors and buttons that could not be broken.
- Fixed Metal performance on Apple GPUs and renderer selection on macOS. A saved renderer the build does not support now falls back to Auto instead of stopping startup.
- Fixed auto login on macOS.
- Fixed OpenGL problems on Linux and a VSync bug.
- Fixed the sky, sun and moon when World Resolution is below 100%.
- Fixed settings changes resetting fullscreen.
- Fixed painting lighting, Essentials disposal signs, dropped items not merging and jukebox track names.
- Fixed the charcoal icon, and a slab placed on a matching slab now shows as a double slab straight away in multiplayer.
- Fixed `/give sign` and similar names giving the block instead of the item, and HowManyItems giving the wrong kind of log, wool or dye in multiplayer.
- Fixed text glyphs and the HowManyItems screen with certain texture packs.
- Chat link underlines now match the colour of the link text.
- Tidied the layout of the settings menus.

## Notes

- The game executable is now named `oxide-client` (previously `hydra-client`). Existing worlds, settings and texture packs are kept.
