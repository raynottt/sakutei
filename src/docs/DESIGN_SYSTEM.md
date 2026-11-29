# SAKUTEI — Visual Design System

> Visual Atelier × Japanese Editorial  
> A crafted instrument for shaping a personal Windows environment.

## 1. Art direction

The interface should feel like a carefully composed editorial workspace: confident typography, a deliberate grid, rich but restrained surfaces, asymmetrical accents, and useful visual previews.

The Japanese reference is compositional, not decorative. Do not scatter random kanji, use anime motifs, cherry-blossom clichés, a giant red sun, katana imagery, or cyberpunk styling. Do not imitate SHIORI's red/graphite palette or archive-oriented visual language.

## 2. Six application themes

These are themes for the SAKUTEI application UI, not Windows desktop themes. Preserve the names and seed colors.

### SORA — 空 (recommended initial default)
Deep sky blue; calm, technical, airy. Dark.
- Base: #111D32
- Surface: #1C2D48
- Elevated: #294363
- Accent: #5792C9
- Accent-soft: #9CCBF0
- Text: #EAF3FC

### MATCHA — 抹茶
Botanical green; organic and grounded. Dark.
- Base: #17251D
- Surface: #23372A
- Elevated: #344C38
- Accent: #66875B
- Accent-soft: #A9C87E
- Text: #EAF0D9

### FUJI — 藤
Lavender and wisteria; artistic and expressive. Light.
- Base: #F2EFF9
- Surface: #E5DDF2
- Elevated: #C9B7E2
- Accent: #A58BCA
- Accent-soft: #8065B0
- Text: #403358

### HINOKI — 檜
Warm wood and amber; tactile and crafted. Dark.
- Base: #211F19
- Surface: #302C22
- Elevated: #443B2C
- Accent: #756044
- Accent-soft: #B28A59
- Text: #F4EEE2

### SUIREN — 睡蓮
Aquatic teal; fresh and atmospheric. Dark.
- Base: #10282D
- Surface: #194047
- Elevated: #245A60
- Accent: #3C9693
- Accent-soft: #79C8B9
- Text: #DDF2EA

### KOHAKU — 琥珀
Warm paper and gold; editorial and luminous. Light.
- Base: #F5F0DE
- Surface: #EAE0BD
- Elevated: #D6C58F
- Accent: #B89B55
- Accent-soft: #89733C
- Text: #393522

## 3. Semantic tokens

Each theme must define the complete semantic token set centrally:
- background, surface, surface-secondary, surface-elevated;
- text-primary, text-secondary, text-muted;
- border, border-strong;
- accent, accent-hover, accent-subtle;
- selection, focus-ring, disabled;
- success, warning, error.

Do not scatter raw hex values through widgets. Components consume semantic tokens. Validate contrast for text, focus, selected, disabled, and status states in both dark and light themes.

## 4. Layout and density

- Main view: compact header with brand/system status/search; category navigation; catalog grid/list; contextual item inspector; persistent selection/installation summary.
- Cards must show clear identity, concise purpose, source/status, explicit checkbox, and a meaningful preview where available.
- Keep information density practical. Avoid oversized empty cards and decorative whitespace.
- Use consistent spacing, alignment, corner radii, and typography hierarchy.
- Support keyboard navigation, visible focus, scalable text, and reduced-motion preferences where applicable.

## 5. Repository identity

Repository badges and documentation accents should use SORA blues, not the red palette of SHIORI. Prefer readable badges with restrained blue tones and accurate status labels.
