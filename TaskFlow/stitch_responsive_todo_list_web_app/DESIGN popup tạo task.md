---
name: Workspace Canvas
colors:
  surface: '#faf9f8'
  surface-dim: '#dadad9'
  surface-bright: '#faf9f8'
  surface-container-lowest: '#ffffff'
  surface-container-low: '#f4f3f2'
  surface-container: '#eeeeed'
  surface-container-high: '#e9e8e7'
  surface-container-highest: '#e3e2e1'
  on-surface: '#1a1c1c'
  on-surface-variant: '#49473f'
  inverse-surface: '#2f3130'
  inverse-on-surface: '#f1f0ef'
  outline: '#7a776e'
  outline-variant: '#cbc6bc'
  surface-tint: '#615e57'
  primary: '#21201a'
  on-primary: '#ffffff'
  primary-container: '#37352f'
  on-primary-container: '#a19d95'
  inverse-primary: '#cbc6bd'
  secondary: '#435f88'
  on-secondary: '#ffffff'
  secondary-container: '#b4d0ff'
  on-secondary-container: '#3d5981'
  tertiary: '#002614'
  on-tertiary: '#ffffff'
  tertiary-container: '#0c3d25'
  on-tertiary-container: '#78a889'
  error: '#ba1a1a'
  on-error: '#ffffff'
  error-container: '#ffdad6'
  on-error-container: '#93000a'
  primary-fixed: '#e7e2d9'
  primary-fixed-dim: '#cbc6bd'
  on-primary-fixed: '#1d1c16'
  on-primary-fixed-variant: '#494740'
  secondary-fixed: '#d4e3ff'
  secondary-fixed-dim: '#acc8f6'
  on-secondary-fixed: '#001c3a'
  on-secondary-fixed-variant: '#2b486f'
  tertiary-fixed: '#bceecc'
  tertiary-fixed-dim: '#a0d2b1'
  on-tertiary-fixed: '#002111'
  on-tertiary-fixed-variant: '#214f36'
  background: '#faf9f8'
  on-background: '#1a1c1c'
  surface-variant: '#e3e2e1'
typography:
  headline-xl:
    fontFamily: Inter
    fontSize: 40px
    fontWeight: '700'
    lineHeight: 48px
    letterSpacing: -0.03em
  headline-xl-mobile:
    fontFamily: Inter
    fontSize: 30px
    fontWeight: '700'
    lineHeight: 38px
    letterSpacing: -0.02em
  headline-lg:
    fontFamily: Inter
    fontSize: 30px
    fontWeight: '600'
    lineHeight: 38px
    letterSpacing: -0.02em
  headline-md:
    fontFamily: Inter
    fontSize: 24px
    fontWeight: '600'
    lineHeight: 32px
    letterSpacing: -0.015em
  headline-sm:
    fontFamily: Inter
    fontSize: 20px
    fontWeight: '600'
    lineHeight: 26px
    letterSpacing: -0.01em
  body-lg:
    fontFamily: Inter
    fontSize: 16px
    fontWeight: '400'
    lineHeight: 24px
    letterSpacing: -0.005em
  body-md:
    fontFamily: Inter
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
    letterSpacing: 0em
  body-sm:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: '400'
    lineHeight: 16px
    letterSpacing: 0em
  label-md:
    fontFamily: Inter
    fontSize: 14px
    fontWeight: '500'
    lineHeight: 18px
    letterSpacing: 0em
  label-sm:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: '500'
    lineHeight: 16px
    letterSpacing: 0.01em
  label-xs:
    fontFamily: Inter
    fontSize: 11px
    fontWeight: '600'
    lineHeight: 14px
    letterSpacing: 0.02em
rounded:
  sm: 0.125rem
  DEFAULT: 0.25rem
  md: 0.375rem
  lg: 0.5rem
  xl: 0.75rem
  full: 9999px
spacing:
  gutter: 1rem
  gutter-sm: 0.5rem
  gutter-lg: 1.5rem
  margin: 1.5rem
  margin-mobile: 1rem
  margin-desktop: 3rem
  space-xs: 0.25rem
  space-sm: 0.5rem
  space-md: 0.75rem
  space-lg: 1rem
  space-xl: 1.5rem
---

## Brand & Style

This design system embraces an ultra-clean, minimalist, utility-first workspace aesthetic engineered to eliminate cognitive friction and center user focus directly on content. Drawing from modern functional minimalism, the interface treats UI chrome as a quiet, subservient layer—structured typography, precise whitespace, and soft neutral surfaces take precedence over expressive ornamentation.

The visual tone is calm, intellectual, and deliberate. Interfaces should feel like a fine, heavyweight sheet of paper: tactile yet weightless, structured yet unconstrained. Interactive surfaces remain invisible or muted until hovered, providing an atmosphere of calm confidence that scales seamlessly from a single personal note to a complex enterprise workspace database.

## Colors

The palette is anchored by the signature warm charcoal primary `#37352F`, set against pure `#FFFFFF` page space and a warm off-white canvas `#F7F6F5` for sidebars and secondary structural tiers. Contrast is controlled through precise alpha values of the primary charcoal rather than synthetic greys, ensuring warm, consistent undertones throughout:

- **Primary Text & Icons:** `#37352F` (100% opacity)
- **Secondary / Muted Text:** `rgba(55, 53, 47, 0.65)`
- **Tertiary / Placeholder Text:** `rgba(55, 53, 47, 0.45)`
- **Hover Background:** `rgba(55, 53, 47, 0.08)`
- **Active Background:** `rgba(55, 53, 47, 0.12)`
- **Hairline Borders:** `rgba(55, 53, 47, 0.09)` or `#EDEDEB`

Semantic tag chips and database cell badges utilize soft, low-saturation tint backgrounds paired with deep, readable text variants:
- **Default / Neutral Gray:** Background `#EBECED`, Text `#32302C`
- **Blue (Work / Context):** Background `#DDEBF1`, Text `#28456C`
- **Green (Done / Success):** Background `#DDEDEA`, Text `#2B593F`
- **Orange (In Progress):** Background `#FAEBDD`, Text `#854C1D`
- **Red (Urgent / Blocked):** Background `#FBE4E4`, Text `#6C2929`
- **Purple (Project / Scope):** Background `#EAE4F2`, Text `#49297E`
- **Yellow (Pending / Attention):** Background `#FBF3DB`, Text `#89632A`

## Typography

Typography relies on a crisp, modern sans-serif engine. The hierarchy is tight, rigorous, and editorial. Headlines feature slight negative tracking to balance visual weight against body copy, while small tags and table column labels use slightly loosened letter spacing for rapid scanning.

- Titles (`headline-xl`, `headline-lg`) represent page titles and database board groupings.
- Section headers (`headline-md`, `headline-sm`) structure long-form documents and side panels.
- Content body (`body-lg`, `body-md`) powers document paragraphs, nested list items, and table cells.
- Utility labels (`label-md`, `label-sm`, `label-xs`) govern badge tags, breadcrumbs, sidebar navigation nodes, and table column headers.

## Layout & Spacing

The layout model implements a fluid canvas containing a centered document spine with flexible utility panels. 

- **Page Grid & Canvas:** The default document spine centers at an optimal reading measure between `720px` and `900px`, expandable to a full-width fluid canvas for multi-column databases and board views.
- **Sidebar & Panels:** The primary navigation resides in a fixed or collapsible 240px–280px left rail. Secondary flyouts and database side-peeks occupy a 480px–640px overlay drawer.
- **Rhythm & Increments:** Element gaps adhere to an incremental 4px base scale:
  - `space-xs` (4px): Micro-spacing between sibling icons, tag interior margins, and inline chips.
  - `space-sm` (8px): Gaps between list blocks, table cell paddings, and menu row items.
  - `space-md` (12px): Standard spacing between form controls, toolbar utilities, and block handles.
  - `space-lg` (16px): Document block margins, card body paddings, and board column separations.
  - `space-xl` (24px): Major section divides and database header margins.
- **Breakpoints:**
  - `Mobile` (< 640px): Sidebar transitions into a drawer; board columns collapse into vertical stacks or horizontally scrollable lanes; margins drop to `16px`.
  - `Tablet` (640px – 1024px): Sidebar folds into an icon rail or toggle; document widths fluidly adjust with `24px` guttering.
  - `Desktop` (> 1024px): Persistent sidebar option with full split-screen and multi-column editing support.

## Elevation & Depth

Visual depth is strictly flat-to-ambient. Traditional multi-level drop shadows are eliminated in favor of hairline borders (`1px solid rgba(55, 53, 47, 0.09)`), subtle tonal tiering, and soft micro-shadows.

1. **Surface 0 (Base Canvas):** `#F7F6F5` for sidebars, navigation docks, and peripheral application panels.
2. **Surface 1 (Document Page):** `#FFFFFF` unbordered or bounded with a `1px` hairline divider, providing clean paper contrast against the peripheral canvas.
3. **Surface 2 (Floating Popovers & Menus):** Pure `#FFFFFF` lifted with a dual-layer micro-shadow: `0 1px 2px rgba(15, 15, 15, 0.04), 0 4px 14px rgba(15, 15, 15, 0.08)` coupled with an explicit hairline border.
4. **Surface 3 (Modal Dialogs & Side Peeks):** `#FFFFFF` paired with an elevated scrim shadow: `0 8px 30px rgba(15, 15, 15, 0.12)` alongside a dimmed backdrop overlay of `rgba(15, 15, 15, 0.3)`.

## Shapes

The interface embraces a compact, soft geometry governed by subtle 4px to 6px radii. This creates an organized, crisp environment that feels structural without being sharp:

- **Tags, Inputs & Buttons:** Strict `4px` corner radii.
- **Floating Menus & Popovers:** `6px` corner radii to maintain balance against inner 4px list items.
- **Modals & Cards:** `6px` to `8px` max corner radii.
- **Checkboxes:** `3px` corner radii for a distinct square-form sheet checkbox feel.

## Components

### Buttons
- **Subtle / Ghost (Default):** Transparent background, `#37352F` label; transitions to `rgba(55, 53, 47, 0.08)` on hover and `rgba(55, 53, 47, 0.12)` on active press.
- **Filled / Primary:** `#37352F` background with `#FFFFFF` text and `4px` radius. Active state scales slightly down (`transform: scale(0.98)`).
- **Icon Buttons:** `28px × 28px` hit targets with centered 16px glyphs; transparent resting state; `rgba(55, 53, 47, 0.08)` hover.

### Database Tables & List Views
- **Table Cells:** `32px` minimum row height, bordered with `1px solid rgba(55, 53, 47, 0.09)`. Text truncates cleanly with ellipsis. 
- **Column Headers:** Monospaced or `label-sm` with subtle icons on left; full cell background reacts to hover with `rgba(55, 53, 47, 0.04)`.
- **List Rows:** Full-width row hovering triggers hover surface and reveals contextual action menus (e.g., drag handles, "+", "...") on the outer edges.

### Checkboxes
- **Base Box:** `16px × 16px` dimension with a `3px` border radius, bounded by `1.5px solid rgba(55, 53, 47, 0.35)`.
- **Checked State:** Instant transition to `#2383E2` (or `#37352F` in minimalist mode) fill with an inner white checkmark stroke animating outward (`stroke-dashoffset`). Body text adjacent transitions to `rgba(55, 53, 47, 0.45)` with `line-through`.

### Chips & Badges
- **Status Badges:** Compact height of `20px` to `22px`, `padding: 0 6px`, `4px` border radius, `label-sm` font weight (`500`). Colors strictly match the designated soft semantic palette without borders.

### Input Fields & In-place Editors
- **Inline Editing:** Form inputs and title fields appear borderless in idle reading state, mirroring static typography. Focus triggers a `1px solid rgba(55, 53, 47, 0.16)` border or subtle underline with zero layout shift.
- **Standard Input:** `32px` height, `4px` radius, hairline border `rgba(55, 53, 47, 0.16)`, crisp white background, focus ring with `rgba(35, 131, 226, 0.35)` blur.

### Board Cards (Kanban)
- Background `#FFFFFF`, `1px solid rgba(55, 53, 47, 0.09)`, subtle `4px` radius. Shadow `0 1px 2px rgba(15, 15, 15, 0.04)`. Hover slightly elevates shadow to `0 3px 6px rgba(15, 15, 15, 0.07)`.