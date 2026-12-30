# Changelog

## Unreleased

- Add a Data Inspector panel to the right of the byte columns, showing the selected bytes (or the
  cursor byte when the selection is shorter than two bytes) as binary, octal, signed and unsigned
  integers, LEB128, half and full floats, a GUID and text in ASCII, UTF-8, UTF-16, GB18030, BIG5
  and SHIFT-JIS, with a Little Endian toggle.
- Fall back to the platform's CJK fonts for glyphs the editor font lacks, so Chinese interface text
  and decoded CJK characters render instead of boxes.
- Clicks to the right of the hex and ASCII columns no longer hit the last byte of the row.

## 0.2.3

- Require Winc 0.4.1 or later for ranged reads and writes, canvas editing commands and `openWithOnly`.
- List Hex Editor in Open With for every file instead of only known binary extensions.
- Show the plugin file icon for `.bin` and `.hex` files only.
- Keep unsaved edits and undo history when another program writes the open file, and ask whether to
  reload from disk or keep the edits.

## 0.2.2

- Ship the plugin icon in the package.
- Fall back to whole-file chunked saving on hosts without ranged patches (Winc 0.4.0), and refuse
  files over Winc's 16 MiB inline limit instead of failing with an invalid request.
- Save on a background thread with per-page locks so the other pages stay responsive.
- Cache the patch layout, record typed runs as one splice, and keep undo within its byte and batch
  limits.
- Read only the font headers and name tables when listing installed fonts instead of loading whole
  font files.
- Reuse the frame buffer and hold the glyph cache lock once per frame.
- Probe remote files every five seconds instead of every frame.

## 0.2.1

- Keep wheel scrolling in place instead of snapping back to the cursor, and hide the caret when the
  cursor is outside the viewport.
- Show the selection and caret in the hex column when the ASCII column does not fit.
- Apply a single hex digit to a multi-byte selection and collapse the selection.
- Stop no-op typing from joining an older undo batch or keeping a stale redo branch.
- Clear old disk offsets from undo history after saving so undo still restores the previous bytes.
- Report `Fault::Readonly` with the read-only message.
- Refuse deletions of selections larger than the block cache instead of looping.
- Make the Menlo family test independent of the fallback font.

## 0.2.0

- Insert and delete bytes: Insert inserts a `0x00` byte at the cursor, Delete removes the current
  byte or the selection, and Backspace removes the previous byte.
- Files can grow and shrink; saves send variable-length patches, and large change sets stream the
  whole file at its new length.
- Ctrl/Cmd+Delete and Ctrl/Cmd+Backspace clear a nibble or a byte; Cut removes the selected bytes.
- Undo and redo cover inserts and deletes, and keep working across saves.
- Refresh the cached blocks after saving so the view shows the written bytes.

## 0.1.0

- First release.
- Open binary files in an offset, hexadecimal and ASCII view drawn on a canvas with the editor's font
  and theme colours.
- Edit single hex nibbles or ASCII bytes, with undo, redo, copy, cut, paste and select all.
- Load only the visible blocks through ranged reads and save back as one patch, or as a chunked
  whole-file write when the change set is too large for a single patch.
- Detect changes made on disk while the file is open and reload instead of overwriting them.
- English and Simplified Chinese interface text.
