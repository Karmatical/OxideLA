# Chat links and scrolling

In multiplayer, press **T** to open chat or **/** to start a command.
Rebind **Open Chat** in **Options > Controls**. The mouse wheel and
**Page Up**/**Page Down** scroll through wrapped history rows. A position
indicator appears when messages exceed the visible rows.

Open **Options > Multiplayer Settings** to adjust chat. The message area
defaults to 320 px wide, 180 px high when focused and 90 px high when
unfocused. Chat Scale ranges from 50% to 150% and defaults to 100%. It scales
messages, backgrounds, links and the scroll indicator above the hotbar.
Opacity defaults to 100%. Colors can be turned off. Hiding chat hides the
message area and leaves the composer available for commands.

The chat input uses the Hydra Java Improved Chat styling. A `|` caret blinks
every 300 ms, and selected text gets a translucent white overlay across the
height of the input bar. The caret stays at the insertion point as the text
scrolls horizontally.

Web Links underlines HTTP/HTTPS and `www.` links and makes them clickable
while chat is open. Each underline takes the colour of the link text above
it, changing where a colour code splits the link. Prompt on Links defaults to ON and shows the address and
an external-website warning before opening. With the prompt off, clicking
a link opens it directly. **Open website** launches the
default browser; **Cancel** or Escape returns to chat. The draft and scroll
position are retained. Links spanning multiple chat rows retain the same target.
Other URI schemes do not launch applications.

Tests cover formatted and wrapped links, scaled click targets, confirmation actions,
draft preservation, scroll limits, caret placement and selection geometry. GPU
captures of the underlines, dialog and selection are in `.local/screenshots/chat-links/`.
Tests never launch an external website.
