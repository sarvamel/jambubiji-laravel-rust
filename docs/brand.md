# Brand

> Pending wordmark. The files in `assets/` still spell `karung`, the name this kernel had before the
> package split. A `pisangkempes` wordmark is not designed yet, so the README shows no logo. Keep the
> assets out of public announcements until the wordmark is redrawn.

The karung logo follows the same visual DNA as `manifesting`, `depot-laravel-rust`,
`everything-laravel-rust`, and `nanasmuda-laravel-rust`: one soft blue dot above a quiet, technical
wordmark on a 520×200 canvas.

## Assets

| File | Size | Use |
| --- | --- | --- |
| `assets/logo.svg` | 520×200 | Wordmark on light backgrounds |
| `assets/logo-dark.svg` | 520×200 | Wordmark on dark backgrounds |
| `assets/logo-lockup.svg` | 520×200 | Same as `logo.svg`, kept for compatibility |
| `assets/logo-lockup-dark.svg` | 520×200 | Same as `logo-dark.svg`, kept for compatibility |
| `assets/logo-mark.svg` | 128×128 | Standalone mark on light backgrounds |
| `assets/logo-mark-dark.svg` | 128×128 | Standalone mark on dark backgrounds |
| `assets/app-icon.svg` | 128×128 | Rounded navy tile for app icons and favicons |
| `assets/review.html` | - | Review page for light, dark, and small sizes |

All files are self-contained SVG. The wordmark and mark are outlined from Archivo SemiBold, so no
font is loaded at render time.

## DNA values

| Token | Value |
| --- | --- |
| Canvas | `0 0 520 200` |
| Dot | `cx="260.00" cy="47.75" r="4.5"` |
| Wordmark baseline | `y="136"` |
| Typeface | Archivo SemiBold, outlined |
| Light ink | `#1F2A44` |
| Light dot | `#7FA6C9` |
| Dark ink | `#EEF2F8` |
| Dark dot | `#8FB7D8` |
| App icon tile | `#1F2A44`, 28 px radius |
| App icon letter | `#F8FAFC` |

## Construction

- The wordmark is `karung` in Archivo SemiBold at 80 px with -1 px letter spacing, centered on the
  canvas.
- The dot keeps the reference position: center at `y 47.75`, which is 88.25 px above the wordmark
  baseline, matching `depot` and `nanasmuda`.
- The mark is a lowercase `k` scaled to 35.64 px tall, the same visual height as the sibling marks,
  and centered on a 128×128 canvas. The dot's bottom edge sits 4.83 px above the letter.
- The app icon places the mark on the navy tile without the outer wordmark.

## Clear space and minimum size

- Clear space around the wordmark: at least the dot diameter (9 px at reference size) on every side.
- Minimum digital width: 160 px for the wordmark, 24 px for the mark, 16 px for the app icon.
- Do not place the light wordmark on a mid-tone background without a solid light surface behind it.

## Do

- Use the lockup when the name should read as a word.
- Use the mark when the name is already present, such as a favicon or an app icon.
- Keep the dot. It is the family signature.

## Do not

- Recolor outside the tokens above.
- Add gradients, shadows, outlines, or extra punctuation.
- Rearrange the dot or remove it.
- Stretch, rotate, or re-space the wordmark.
- Use the dark wordmark on a light background, or the light wordmark on navy.

## Review

Open `assets/review.html` over HTTP to check light, dark, 320 px, 200 px, 64 px, 32 px, and 16 px:

```sh
cd assets && python3 -m http.server 4173
```

Then open `http://127.0.0.1:4173/review.html`.
