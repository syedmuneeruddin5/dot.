# Design

The single source of colour, spacing, radius, type and motion. Components read these
values; they never invent their own.

## Direction

Quiet: roomy, low contrast, dark. Closer to Notion than to Linear, and the list is the
only thing on screen. Monochrome except for the Priority circles and their faint group tints.
Quiet does not mean flat: small, low-key details can add craft as long as they stay subtle.

The window is 560×420: acrylic blur behind a rounded card (8px) with a dark tint. When
acrylic is unavailable the card stays rounded with a solid tint.

## Colour

| Token | Value | Use |
| --- | --- | --- |
| `--tint` | `#0e0e0f` | Card tint over the blurred acrylic (`window.tint`) |
| `--tint-opacity` | `0.8` | Tint strength over acrylic; the solid fallback uses full `--tint` (`window.tint_opacity`) |
| `--text` | `#d4d4d6` | Item text |
| `--text-hover` | `#f2f2f3` | Item text under the pointer |
| `--done-text` | `#7e7e82` | Checked item text |
| `--row-hover` | `rgba(100, 100, 100, 0.05)` | Row tint under the pointer |
| `--check-stroke` | `rgba(255, 255, 255, 0.3)` | Unchecked box outline |
| `--check-stroke-hover` | `rgba(255, 255, 255, 0.5)` | Unchecked box outline under the pointer |
| `--check-fill` | `rgba(255, 255, 255, 0.18)` | Checked box fill and outline |
| `--check-mark` | `#ffffff` | Check mark |
| `--caret` | `rgba(255, 255, 255, 0.78)` | Text caret |
| scrollbar | `rgba(100, 100, 100, 0.15)` | Scrollbar thumb |

### Priority colour

The `classic` theme is the default. `twilight` and `ember` are optional config themes.

| Token | Classic | Twilight | Ember | Use |
| --- | --- | --- | --- | --- |
| `--priority-high` | `#e57f85` | `#b592ff` | `#f08072` | High Priority circle and tint |
| `--priority-medium` | `#ccae63` | `#d29a63` | `#d9a35e` | Medium Priority circle and tint |
| `--priority-low` | `#82b68e` | `#62a8a0` | `#7f9ec2` | Low Priority circle and tint |

Priority also uses `--priority-tint` `4%` (row box tint over the card), `--priority-dim`
`0.65` (circle resting opacity), `--priority-ring` `0.85` (None ring resting opacity)
and `--priority-hover-fill` `rgba(255, 255, 255, 0.06)` (None circle hover fill).

## Type

Both faces are bundled locally as woff2, OFL-1.1. No network requests.

| Role | Family | Size | Weight | Colour | Line height | Tracking |
| --- | --- | --- | --- | --- | --- | --- |
| Heading | Instrument Serif | 20px | 400 | `#c2c2c6` | 1.2 | `0.005em` |
| Item | Instrument Sans | 16px | 400 | `--text` | 1.5 | normal |

## Space

| Token | Value | Use |
| --- | --- | --- |
| `--pad-x` | 24px | Left and right of the list |
| `--pad-top` | 26px | Above the heading |
| `--pad-bottom` | 24px | Below the last item |
| `--heading-gap` | 8px | Heading to first item |
| `--row-gap` | 12px | Checkbox to item text |
| `--row-pad-y` | 5px | Item padding above and below |
| `--row-height` | 34px | Minimum item height |
| `--check-top` | 4px | Checkbox from the top of the row |
| `--priority-size` | 10px | Priority circle |
| `--priority-hit` | 34px | Priority button hit target, fills the row height |
| `--priority-right` | 11px | Priority hit target from the right edge; the circle centre is 28px in |
| `--priority-gap` | 10px | Gap between Priority groups |

## Radius

| Token | Value | Use |
| --- | --- | --- |
| `--card-radius` | 8px | Window card; matches Windows' own 8px rounding |
| `--row-radius` | 8px | Item hover tint |
| checkbox | 4px | Checkbox |
| scrollbar | 999px | Scrollbar thumb |

## Checkbox

16px square, 1.5px stroke. Checked: the box fills `--check-fill` and draws a white mark.
The mark is a 10px SVG with a 1.6px stroke and round caps and joins.

## Priority

A 10px circle sits at the right of an Item's first line, inside a 34px hit target that
fills the row height. It appears on row hover or when the row has the Caret, rests at
`--priority-dim` and reaches full colour on its own hover. None is a 1.5px
`--check-stroke` ring. The circle is solid `--priority-hue` unless a style changes it.

`ui.priority_circle` sets the style; `coin` is the default.

| Style | Recipe |
| --- | --- |
| `flat` | Solid `--priority-hue` |
| `satin` | A 145deg gradient: 58% hue mixed with white, hue at 50%, 60% hue mixed with black; 1px downward shadow at 40% black |
| `coin` | A 140deg gradient: 35% hue mixed with white, hue at 45%, 45% hue mixed with black; a 0.5px white 22% rim and a 1px downward shadow at 45% black; an inset 2px dark radial centre (`#26262c` to `#101013`) with an inset top shadow |

## Scrollbar

5px wide, 999px radius, 2px from the right edge and 4px from the top. The track ends 4px
above the bottom edge and the thumb is never shorter than 28px. Hidden until the list moves.

## Motion

Every animation uses Motion, and reduced motion is respected.

| Motion | Values |
| --- | --- |
| Open | opacity 0 → 1 and y 6px → 0, 160ms, `cubic-bezier(0.22, 1, 0.36, 1)` |
| Hide | instant, no fade |
| Checkbox | border-colour and background-colour, 120ms ease |
| List / remove | the row fades to 0 over 100ms while the gap closes over 140ms, `cubic-bezier(0.22, 1, 0.36, 1)` |
| List / move | the row glides to its new slot over 140ms, `cubic-bezier(0.22, 1, 0.36, 1)`; no scale, lift or fade |
| List / add | instant, no fade and no glide |
| List / undo, redo and reduced motion | instant, no fade and no glide |
| Scrollbar | fade 200ms ease-out, hides 700ms after the list stops moving |
| Priority | circle opacity, colour and shadow, row tint and button fade, 120ms ease |
