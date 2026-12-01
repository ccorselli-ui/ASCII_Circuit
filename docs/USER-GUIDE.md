# ASCII Circuit — User Guide

ASCII Circuit draws electronic circuits out of plain text characters. The result can be pasted into e-mails, forum posts, source code comments, documentation or chat messages and looks the same everywhere a monospaced font is used.

## The window

- **Top bar:** File, Edit, View and Help menus; undo/redo; light/dark theme; show/hide the properties panel; **Copy** (whole drawing as text) and **Export ASCII** (save as `.txt`).
- **Left panel:** the tools and the component library (with a search field).
- **Drawing area:** the character grid in the middle. Each cell holds one character.
- **Right panel (Properties):** options for the current tool, the current selection, the canvas size and the output settings.
- **Status bar:** a hint for the current tool, the cell under the pointer (column · row), the canvas size and the zoom.

On small screens (phones, narrow windows) the side panels slide in from the buttons in the top bar.

## Tools

| Tool | Key | How to use it |
|---|---|---|
| **Select** | `V` | Click a component, a word or a piece of wire to select it. Drag on empty space to select an area. Drag a component or the selection to move it. Arrow keys move the selection by one cell. Double-click selects a component. |
| **Component** | `C` | Pick a symbol on the left, then click in the drawing to place it. `R` turns it clockwise, `Shift+R` anticlockwise, or choose the direction E/S/W/N on the right. |
| **Wire** | `W` | Drag from start to end. The wire gets one bend; its direction follows your first movement, and holding `Shift` flips it. Corners are `.` and `'` (round) or `+` (square). Where a wire ends on the side of another one, a junction dot `o` is set. Crossings can be drawn straight over or with a hop `)`. |
| **Line** | `L` | Drag to draw a straight line of `-`, `|`, `/` or `\`. |
| **Box** | `B` | Drag to draw a rectangle. |
| **Text** | `T` | Click and type. `Enter` starts the next line below, `Backspace` deletes, `Esc` stops typing. |
| **Character** | `P` | Click or drag to put the chosen character (pick it on the right). |
| **Eraser** | `E` | Click or drag to erase; the size is set on the right. |

## Turning components

- **While placing:** `R` / `Shift+R`, the *Turn left* / *Turn right* buttons, or the E/S/W/N buttons in the properties panel.
- **After placing:** with the Select tool, point at the component and press `R` (`Shift+R` turns back); or right-click it and choose *Turn right* / *Turn left*; or select it and use the buttons in the selection card.

The app recognises components from the library and swaps in the drawing for the new direction, so labels such as `&`, `>=1` or `NTC` stay readable. Wires connected to a turned component are not moved; redraw them where needed. Areas that are not a library component are turned character by character.

## Selections

With something selected you can:

- **Copy** (`⌘/Ctrl+C`), **Cut** (`⌘/Ctrl+X`), **Paste** (`⌘/Ctrl+V`; the pasted block follows the pointer until you click)
- **Delete** (`Del` or `Backspace`)
- **Turn** (`R` / `Shift+R`) and **Mirror** (`M`)
- **Save as my component:** type a name in the selection card and click *Save*. Your components appear under *My components* in the library.

## Copying into other programs

*Copy* puts the drawing on the clipboard in a way that keeps it aligned:

- **Word, Outlook, Teams, mail:** the desktop app also places a monospaced HTML block on the clipboard, so the columns stay in place.
- **Protect indentation** (on by default): spaces at the start of a line are copied as non-breaking spaces. They are exactly as wide, but programs like Teams don't remove them, so no line shifts.
- **Copy as code block (```):** wraps the text in ```` ``` ```` for chats, forums, GitHub and other Markdown places.
- **Unicode lines:** turns `- | . ' +` into solid lines `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` when copying and exporting.

If a program still shows the drawing shifted, set its font to a monospaced one (Consolas, Courier New, Menlo, …).

## Files

| Menu | What it does |
|---|---|
| File → New / Open / Save / Save as | Drawings are saved as `.json` (see below). Plain `.txt` files can be opened too. |
| File → Export ASCII (.txt) | The drawing as text, empty margins removed. |
| File → Export as image (.svg) | A picture of the drawing for documents and web pages. |
| File → Import ASCII text | Loads a text file as a block you can place anywhere. |
| File → Copy whole drawing | The same as the *Copy* button. |
| File → Import / Export component library | Exchange your own components as `.json`. |

The app also remembers the last drawing, all settings and your own components on its own. They are stored in:

- macOS: `~/Library/Application Support/ascii-circuit/`
- Windows: `%APPDATA%\ascii-circuit\data\`
- Linux: `~/.local/share/ascii-circuit/`

### Drawing file (`.json`)

```json
{ "format": "ascii-circuit", "version": 1, "cols": 120, "rows": 60, "lines": ["  .-.", "  | |", "..."] }
```

### Component library (`.json`)

Directions `e`, `s`, `w`, `n`; any missing direction is made by turning the others.

```json
{
  "format": "ascii-circuit-library",
  "components": [
    { "name": "My part", "e": ["-[X]-"], "s": [" | ", "[X]", " | "] }
  ]
}
```

## The canvas

- *Columns* / *Rows* in the properties panel change the size; *Fit to drawing* shrinks it around what you drew.
- Right-click the canvas to insert or delete a row or column at that place.
- `G` shows or hides the dot grid.

## Keyboard shortcuts

| Keys | Action |
|---|---|
| `V` `C` `W` `L` `B` `T` `P` `E` | Tools: Select, Component, Wire, Line, Box, Text, Character, Eraser |
| `R` / `Shift+R` | Turn component or selection right / left |
| `M` | Mirror selection |
| `Shift` (while dragging a wire) | Flip the wire's bend |
| Arrow keys | Move the selection by one cell |
| `Del` / `Backspace` | Delete the selection |
| `Esc` | Cancel / stop |
| `G` | Grid on/off |
| Space + drag, middle mouse button | Move the view |
| `⌘/Ctrl + Z`, `⌘/Ctrl + Shift + Z` | Undo, redo |
| `⌘/Ctrl + C / X / V` | Copy, cut, paste |
| `⌘/Ctrl + A` | Select everything |
| `⌘/Ctrl + S`, `⌘/Ctrl + Shift + S` | Save, save as |
| `⌘/Ctrl + O`, `⌘/Ctrl + N` | Open, new |
| `⌘/Ctrl + E` | Export ASCII |
| `⌘/Ctrl + +`, `⌘/Ctrl + -`, `⌘/Ctrl + 0`, `⌘/Ctrl` + wheel | Zoom in, out, 100 %, zoom |

## Language and theme

*View → Language* switches the interface between German and English. The moon/sun button in the top bar (or *View → Dark theme*) switches between dark and light.

## Troubleshooting

- **macOS says the app can't be opened:** right-click → *Open*, or *System Settings → Privacy & Security → Open Anyway*. The app is signed ad hoc but not notarised by Apple.
- **Windows SmartScreen warning:** *More info → Run anyway*. The program is not code-signed.
- **Linux: nothing happens when starting:** start it from a terminal (`./ascii-circuit`) to see messages. It needs a desktop session (X11 or Wayland) with OpenGL.
- **Browser version shows only a picture:** that browser has WebGL switched off. Use the desktop app or a browser with WebGL.
