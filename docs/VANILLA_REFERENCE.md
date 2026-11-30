# Vanilla Beta 1.7.3 reference

Established on 4 November 2026 using the existing MultiMC instance **Vanilla 173**.

- Game directory: `D:\Folders\MultiMC\instances\Vanilla 173\.minecraft`
- Version: `b1.7.3`
- Client JAR: `D:\Folders\MultiMC\libraries\com\mojang\minecraft\b1.7.3\minecraft-b1.7.3-client.jar`
- Verified SHA-1: `43db9b498cb67058d2e12d394e6507722e71bb45`
- Enabled components: Minecraft and LWJGL only.
- Jar mods, instance patches, mods, and coremods: no files found.
- Selected texture pack: Default; no loose terrain/GUI/player-skin overrides found.

The client binary matches the hash in [Mojang's version metadata](https://piston-meta.mojang.com/v1/packages/44f6969326bd45aa00dcd3c4ca3a7c05ebb24c04/b1.7.3.json),
whose metadata hash was also checked against the official version manifest.
The installation was inspected read-only. Game binaries and resources are not
copied into the repository.

## Reference settings

The initial settings are Default textures, Fancy graphics, smooth lighting on,
view bobbing on, anaglyph off, Advanced OpenGL off, Normal difficulty (`2`),
Far render distance (`0`), automatic GUI scale (`0`), mouse sensitivity `0.5`,
and full music/sound volume. The configured frame limiter is `1`.
MultiMC supplies LWJGL `2.9.4-nightly-20150209`; this is recorded separately from
the original game binary. The effective Java runtime still needs recording
when preparing repeatable runtime comparisons.

## Recheck and compare

The machine-specific path is saved in ignored `.local/reference-path.txt`.
Inspection details and a copy of the initial options are under ignored
`.local/reference/`. Recheck the installation before a comparison session:

```powershell
& .\scripts\Test-VanillaReference.ps1
```

For screenshots against original textures, explicitly point Rust173 at this
installation using `Start-Client.ps1 -Assets` or `--assets`. The normal Oxide
asset setting remains separate so custom textures are not confused with vanilla.

Use dedicated reference worlds and matching seeds, positions, times, difficulty,
and graphics settings. Do not use valuable saves for save-format experiments;
create isolated copies for Java/Rust round-trip checks. Record the effective
Java/runtime, framebuffer size, and test inputs with each comparison.

This establishes the vanilla binary/configuration baseline. A separate
[RetroMCP workspace](RETROMCP_REFERENCE.md) has since been prepared, and the
original Java arm swing has been traced. Broader terrain, gameplay, and image
differential comparisons remain work on the parity roadmap.
