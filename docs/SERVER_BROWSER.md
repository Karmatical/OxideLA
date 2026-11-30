# Multiplayer server browser

Only featured and user-saved servers appear. Old School Minecraft (`os-mc.net`)
is first, followed by AlphaPlace! (`alphaplace.net`); both have gold stars.
AlphaPlace joins as Beta 1.1_02 (see [Alpha and Beta 1.1_02 servers](ALPHA_SERVERS.md)).
The API never adds servers to the menu. Featured entries cannot be edited or
deleted. Saved entries support Add/Edit, confirmed Delete and Direct Connect.
The scrolling list fits at least five complete rows at 320x240 logical GUI size,
with additional rows in taller layouts. Rows are 33 logical pixels high, with
more vertical space between text lines and larger profile images. Wheel scrolling and a draggable scrollbar
replace multiplayer paging. Arrow keys keep the selected row in view; Page Up/Down
scroll a viewport. Enter and double-click join the selected server. The list is
clamped after resize or deletion, and visible profile icons follow their rows.

Profile information comes exclusively from the Legacy Tracker v1 API:
`https://servers.api.legacyminecraft.com/api/v1/getServers?type=all&icons=true`.
The client parses its JSON `servers` array after checking `error: false`.
It maps `serverIP`, `numericalIP`, `serverPort`, `onlinePlayers`, `maxPlayers`,
`serverVersion`, `serverDescription` and `serverIcon` into profile metadata.
The hover list uses API-reported usernames, sorted without case-sensitive
duplicates. Only usernames are retained from the player objects; UUIDs, world
names and coordinates are ignored. No HTML, scripts or website-embedded data are scraped.

Each configured server is matched by hostname or recorded IP with its exact
port. Hostname case, a trailing DNS dot and default ports are normalized.
Profile images, counts and versions appear in each existing row. Description/MOTD
text and its hover tooltip are temporarily hidden using `SHOW_SERVER_DESCRIPTIONS`
in `gui.rs`; API/cache description metadata remains available for later use.
Player counts are aligned at the right edge, independently of the server name.
Server versions are right-aligned directly underneath the counts; addresses
remain on the left with enough space reserved to avoid overlapping the version.
Hover over the right-aligned player count for a compact tooltip containing
usernames only, with no heading, count or timestamp footer. The mouse wheel
scrolls long name lists while hovering the count instead of scrolling servers.
Long lists have a small scrollbar; empty and unavailable lists have explicit
messages. Names remain an API snapshot.
Unlisted servers remain joinable with a placeholder image.

HTTP and PNG decoding run on a background worker. Responses have a 15-second
timeout and 4 MiB limit; image decoding has size/allocation limits. The client
never sends game-server status pings. Refresh updates profiles without changing
row order or the selected server.

`legacy-tracker-api-v1.json` caches validated API profile fields in the client
data directory. The previous website cache is not read. Normal loads reuse a
sample for five minutes, while Refresh has a minimum 30-second interval.
Failures fall back to older API data with a Cached label. Without a cache,
profiles report unavailable while joining remains available. An empty successful
API response is valid and marks configured entries as unlisted.

Saved entries use `servers.json` in `settings::root()` (on Windows,
`%LOCALAPPDATA%/OxideClient`) with `name`, `address` and, unless the Edit screen's
Version is Auto, `version` (`b1.1_02` or `a1.2.6`). Legacy `ping` flags are
ignored and removed on the next save. Unreadable saved lists are preserved.
Supply identity with `--username Name` or `scripts/Start-Client.ps1 -Username Name`;
the GUI does not edit identity.

Validation: 280 regular workspace tests passed. The API fixture checks field
mapping, address/port matching, successful empty responses, API errors, malformed
responses, and exclusion of unrelated player details. Player-list hover scrolling is
clamped and leaves the server list unchanged. Layout tests verify five rows at
minimum GUI size, no overlapping controls or page buttons, scroll bounds,
selection visibility and scrollbar dragging. Browser tests confirm that extra
API records never add rows. Cache fallback, images and saved-entry migration
are also covered. A live API check retrieved the os-mc.net image and profile.
The DX12 GPU check rendered two featured servers and five saved entries,
confirmed that image changes affect rendered pixels, and captured the tooltip.
Review images: `.local/screenshots/legacy-tracker-servers.png` and
`.local/screenshots/legacy-tracker-description.png` and
`.local/screenshots/legacy-tracker-players.png`; the scrolled list is captured in
`.local/screenshots/legacy-tracker-scrolled.png`.
