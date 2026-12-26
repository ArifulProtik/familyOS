# cupcake Design System

Quiet, high-craft studio neutrality inspired by Apple HIG clarity. Designed as a single reusable visual language across auth, onboarding, 3D avatar studio, contacts, and chat.

## Principles

1. **Calm surfaces, crisp hierarchy.** Content sits directly on the canvas with generous whitespace and clear type scale. Avoid nested card-inside-card boxes and decorative borders.
2. **One focal moment per surface.** On auth pages, the animated glass artwork carries all the visual boldness while the form stays disciplined and legible.
3. **Declare elevation once.** Use either a hairline border or a soft offset shadow—never both on the same plane.
4. **Honest motion.** Subtle, GPU-composited motion (`transform`, `opacity`) with exponential ease-out (`cubic-bezier(0.22, 1, 0.36, 1)`) and full `prefers-reduced-motion: reduce` support.
5. **Accessible by default.** WCAG AA contrast (≥4.5:1 body, ≥3:1 large text), visible keyboard focus rings, proper label/error associations (`aria-invalid`, `aria-describedby`), and consistent stroke icons (`1.75px`).

## Color Tokens

Defined as semantic CSS custom properties in `resources/css/app.css` and exposed via `@theme inline` so light and dark modes adapt automatically.

| Token             | Light     | Dark      | Usage                                       |
| ----------------- | --------- | --------- | ------------------------------------------- |
| `canvas`          | `#F5F5F7` | `#000000` | Primary page background                     |
| `surface`         | `#FFFFFF` | `#141416` | Inputs, elevated sheets, controls           |
| `surface-subtle`  | `#EBEBF0` | `#1C1C1E` | Secondary fills, pills, subtle hover states |
| `ink`             | `#1D1D1F` | `#F5F5F7` | Primary text                                |
| `ink-muted`       | `#6E6E73` | `#98989D` | Labels, hints, secondary links              |
| `line`            | `#D2D2D7` | `#2C2C2E` | Hairline borders & dividers                 |
| `line-strong`     | `#AEAEB2` | `#3A3A3C` | Hover border emphasis                       |
| `accent`          | `#0071E3` | `#0A84FF` | Primary actions, focus rings, active links  |
| `accent-hover`    | `#0077ED` | `#409CFF` | Primary hover state                         |
| `danger`          | `#D70015` | `#FF453A` | Validation & auth errors                    |
| `danger-surface`  | `#FFF2F2` | `#2A1214` | Error alert tint                            |
| `success`         | `#248A3D` | `#30D158` | Confirmation & status messages              |
| `success-surface` | `#F0FAF2` | `#102416` | Success alert tint                          |

## Typography

- **Primary font:** `Instrument Sans`, falling back to `-apple-system, BlinkMacSystemFont, 'SF Pro Text', ui-sans-serif, system-ui, sans-serif`.
- **Headings:** Tight tracking (`-0.025em`), balanced line wrap, font-weight `600`.
- **Body / Controls:** `15px` (`0.9375rem`) with `1.5` line height for calm scanability.
- **Data / Codes:** `tabular-nums` for timers, counters, and numeric readouts.
- Avoid ALL-CAPS tracked eyebrow labels above headings.

## Radii & Spacing

- Inputs & buttons: `12px` (`rounded-xl`)
- Alerts & compact surfaces: `12px`–`16px` (`rounded-xl` / `rounded-2xl`)
- Featured panels / art frames: `28px` (`rounded-[28px]`)
- Small badges & pills: `9999px` (`rounded-full`)
- Auth form measure: `max-w-[380px]`, vertical field gap `16px` (`space-y-4`)

## Reusable Component Inventory

- **UI Primitives (`resources/js/components/ui/`):**
    - `Button.svelte` — `primary | secondary | ghost | danger`, `sm | md | lg`, `loading`, `fullWidth`
    - `Input.svelte` — label, hint, inline error, `trailing` / `labelTrailing` snippets, accessible attributes
    - `PasswordInput.svelte` — wraps `Input` with accessible show/hide visibility toggle
    - `Checkbox.svelte` — custom rounded checkbox with animated checkmark SVG
    - `Alert.svelte` — `info | success | danger` inline banner with consistent stroke icons
    - `Surface.svelte` — `elevated | glass | subtle` container primitive
    - `Divider.svelte` — hairline divider with optional centered label
    - `BrandMark.svelte` — minimal geometric `cupcake` emblem and wordmark
- **Art (`resources/js/components/art/`):**
    - `AbstractGlassArt.svelte` — layered refracted glass-ribbon artwork with calm GPU-composited drift, optional desktop pointer parallax, and reduced-motion support
- **Layouts (`resources/js/layouts/`):**
    - `AuthLayout.svelte` — asymmetric split-screen shell on desktop, compact art band stack on mobile
