# cupcake Design System

Quiet, high-craft studio neutrality inspired by Apple HIG clarity. Designed as a single reusable visual language across auth, onboarding, 3D avatar studio, contacts, and chat.

## Principles

1. **Light mode default.** The app opens in crisp studio light mode (`color-scheme: light`). Dark mode is opt-in via `.dark` on `<html>` rather than silently mirroring OS dark mode.
2. **Calm surfaces, crisp hierarchy.** Content sits directly on the porcelain canvas with generous whitespace and clear type scale. Avoid nested card-inside-card boxes and decorative borders.
3. **One focal moment per surface.** On auth pages, the sculptural animated glass artwork carries the color and motion while the form stays obsidian-crisp and legible.
4. **Declare elevation once.** Use either a hairline border or a soft offset shadow—never both on the same plane.
5. **Honest motion.** Subtle, GPU-composited motion (`transform`, `opacity`, `translate`, `rotate`) with exponential ease-out (`cubic-bezier(0.22, 1, 0.36, 1)`) and full `prefers-reduced-motion: reduce` support.
6. **Accessible by default.** WCAG AA contrast (≥4.5:1 body, ≥3:1 large text), visible keyboard focus rings, proper label/error associations (`aria-invalid`, `aria-describedby`), and consistent stroke icons (`1.75px`).

## Color Tokens

Defined as semantic CSS custom properties in `resources/css/app.css` and exposed via `@theme inline`.

| Token             | Light (Default) | Dark (`.dark`) | Usage                                       |
| ----------------- | --------------- | -------------- | ------------------------------------------- |
| `canvas`          | `#FAFAFB`       | `#0B0B0F`      | Primary porcelain page background           |
| `surface`         | `#FFFFFF`       | `#14141A`      | Inputs, elevated sheets, controls           |
| `surface-subtle`  | `#F1F1F5`       | `#1D1D26`      | Secondary fills, pills, subtle hover states |
| `ink`             | `#141418`       | `#F5F5F8`      | Primary text                                |
| `ink-muted`       | `#666672`       | `#9898A6`      | Labels, hints, secondary links              |
| `line`            | `#E2E2E8`       | `#2A2A36`      | Hairline borders & dividers                 |
| `line-strong`     | `#C8C8D2`       | `#3C3C4C`      | Hover border emphasis                       |
| `primary`         | `#18181B`       | `#F5F5F8`      | Primary action button fill                  |
| `primary-ink`     | `#FFFFFF`       | `#141418`      | Primary action button text                  |
| `accent`          | `#5E5CE6`       | `#818CF8`      | Focus rings, active links, brand accent dot |
| `accent-hover`    | `#4B49D4`       | `#A5B4FC`      | Active link hover                           |
| `rose`            | `#FB7185`       | `#FB7185`      | Secondary artwork/expressive accent         |
| `danger`          | `#DC2626`       | `#F87171`      | Validation & auth errors                    |
| `danger-surface`  | `#FEF2F2`       | `#2A1216`      | Error alert tint                            |
| `success`         | `#16A34A`       | `#4ADE80`      | Confirmation & status messages              |
| `success-surface` | `#F0FDF4`       | `#102418`      | Success alert tint                          |

## Typography

- **Primary font:** `Instrument Sans`, falling back to `-apple-system, BlinkMacSystemFont, 'SF Pro Text', ui-sans-serif, system-ui, sans-serif`.
- **Headings:** Tight tracking (`-0.025em`), balanced line wrap, font-weight `600`.
- **Body / Controls:** `15px` (`0.9375rem`) with `1.5` line height.
- **Data / Codes:** `tabular-nums` for timers, counters, and numeric readouts.
- Avoid ALL-CAPS tracked eyebrow labels above headings.

## Radii & Spacing

- Inputs & buttons: `12px` (`rounded-xl`)
- Alerts & compact surfaces: `12px`–`16px` (`rounded-xl` / `rounded-2xl`)
- Featured panels / art frames: `28px` (`rounded-[28px]`)
- Small badges & pills: `9999px` (`rounded-full`)
- Auth form measure: `max-w-[380px]`, vertical field gap `16px` (`space-y-4`)

## Routing Convention

- `GET /` renders `auth/Login` directly for guests, and `Welcome` (signed-in app home) once authenticated.
- `GET /login` continues to work for redirects and bookmarks; authenticated users hitting guest-only auth routes redirect to `/`.

## Reusable Component Inventory

- **UI Primitives (`resources/js/components/ui/`):** `Button`, `Input`, `PasswordInput`, `Checkbox`, `Alert`, `Surface`, `Divider`, `BrandMark`
- **Art (`resources/js/components/art/`):** `AbstractGlassArt` (explicit inline SVG gradients — never CSS vars in SVG `stop-color` attributes — with sculpted iris/rose/sky glass forms, silk ribbons, rotating orbital rings, and desktop pointer parallax)
- **Layouts (`resources/js/layouts/`):** `AuthLayout`
