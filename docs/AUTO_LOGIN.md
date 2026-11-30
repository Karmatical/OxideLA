# Server auto login

Auto login is opt-in for Minecraft server `/login` commands. The client captures
the first manually sent `/login <password>` for a connection without an existing
saved record, then displays Save Password/Not Now. Declining, pressing Escape,
disconnecting or changing servers discards the pending password. No file is
written before consent. A manual login also counts as that connection's login
attempt, so accepting storage does not send the password again immediately.

On a later connection, an enabled saved login is sent once as soon as the remote
session finishes joining and receiving its initial terrain. It does not wait for
a server chat prompt, keyboard input or player movement. Repeated frames and
server prompts do not resend it. A failed/changed password can be entered manually
and replaced in the editor; no authentication success is assumed from sending a
command. Other command aliases still require manual login.

Credentials are scoped by hostname/IP, explicit port (default 25565) and player
name. DNS host/player casing, a final DNS dot and equivalent IPv6 spellings are
normalized; distinct ports, aliases, hosts and player accounts remain separate.
Native singleplayer never uses auto login. Connection changes discard pending
consent and reset the one-attempt guard.

## Password management

Multiplayer > expand a server > Auto Login... offers:

- A masked new-password field. Blank preserves an already saved password.
- Auto Login ON/OFF, applied with Save.
- Save, Delete and Cancel. Saving an entered password explicitly authorizes
  storage; Cancel discards entered text. An existing password is never revealed
  or loaded into the field.

The editor uses the launch player name and works for featured or saved servers.
For a direct-connect endpoint, add that address to the server list to manage its
saved login. The password limit leaves room for `/login ` in Beta's 100 UTF-16-unit
chat packet. Saved passwords are not written to `servers.json`, options or chat history.
In-game chat input and received chat remain uncensored, so screenshots of those
can include a manually typed or server-echoed password. Only the settings editor
masks its password field. `/login` arguments are redacted in console logs.

## Storage

`login-passwords.json` lives in the client data directory, separately from the
appearance cache. It contains endpoint/account metadata, enable flags and a
platform-specific password value or Keychain marker. Appearance-cache clearing leaves it untouched.

On Windows, native DPAPI protects each password for the current Windows user;
the endpoint/account key is also required as optional entropy. Moving the file
to another user or machine can make the secrets unreadable. No plaintext fallback
is used. The native buffer is cleared before being released. See Microsoft's
[CryptProtectData documentation](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata).

On Linux, passwords are stored directly in this file as tagged Base64 values.
Base64 is encoding, not encryption: anyone who can read the file can recover the
passwords. Saves create a fresh owner-readable/writable file (mode `0600`) beside
the destination, flush it and rename it into place. Replacing an existing file
also restores these permissions. No package, desktop keyring, external process,
password prompt or network request is needed to save or load passwords. Auto login
still reads the local file and sends once at the existing join-completion trigger.

Old Linux Secret Service markers contain no password. Re-enter and save each old
password once in Auto Login settings, or accept the save prompt after a manual
login. Old markers can also be deleted without installing anything. Oxide does
not access or remove the old desktop keyring items; those can be removed separately
using the desktop's password manager.

On macOS, the password lives in a generic password item named **Oxide Client
Server Login** in the user's Keychain. The settings file keeps the enable flag
and a marker. Items are scoped by the Oxide data directory, server and player.
If you move the data directory or the Keychain item is missing, enter the password
again in Auto Login settings. Items saved under the earlier **Hydra Client Server
Login** name are not read. macOS may ask to unlock Keychain or approve access,
especially after a client rebuild. Deleting a saved login in Oxide removes its
Keychain item.

Other platforms report that secure storage is unavailable. An unreadable or invalid
store leaves manual login usable.

These storage mechanisms do not protect Minecraft Beta's unencrypted network connection.
It is a server-plugin password feature, not Mojang/Microsoft account authentication.
Passwords and decrypted commands are never logged by the auto-login implementation.

## Validation

Focused tests exercise command parsing, console redaction, chat visibility, editor input, consent/decline,
connection changes, exact endpoint/account isolation, one automatic attempt,
Windows DPAPI round trips and scope binding, Linux disk round trips and `0600`
permissions, legacy marker replacement/deletion, disabled entries, replacement and
deletion. Packet tests verify that receiving chat alone does not transmit anything
and that the in-game chat text remains intact. GPU captures review the confirmation and masked
editor under `.local/screenshots/vanilla-parity/`. Live server authentication and
Windows runtime checks on a Windows host remain separate acceptance checks.

To run the save, reload, replace and delete test on macOS with an unlocked
Keychain, use:

```sh
cargo test --locked -p oxide-client login_needs_consent_and_sends_once -- --ignored
```

Original implementation checks: 392 workspace tests passed. `cargo check --locked -p
oxide-client --all-targets` passed with the existing unused `upload_ready` warning.
The full renderer GPU suite passed 52 tests, including the new menu captures and
server-dropdown layouts; its existing entity-lighting camera-motion assertion
still failed. Workspace formatting and strict Clippy remain blocked by existing
repository issues; the new auto-login module passes standalone rustfmt.

The chat/input/join-timing follow-up also passed all 392 workspace tests and the
focused menu GPU regression. Keyboard dispatch now uses the same text-screen
predicate for ordinary typing, editing and paste, including LoginSettings.

The Linux disk-storage follow-up passes all 398 workspace tests (76 ignored),
including all four auto-login tests, and the Windows GNU all-targets cross-check.
The changed module passes rustfmt; workspace formatting and strict Clippy still
report pre-existing issues outside the auto-login module. Windows DPAPI runtime
verification still requires a Windows host.
The full GPU suite passes 52 tests, including the login menus; the previously
recorded `entity_lighting_captures` camera-motion
assertion remains the single failure.
