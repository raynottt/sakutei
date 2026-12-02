# SAKUTEI — Visual Design System

> Visual Atelier × Japanese Editorial  
> A crafted instrument for shaping a personal Windows environment.

## 1. Art direction

The interface is an editorial workspace: confident typography, a deliberate grid, a compact working density, expressive but restrained surfaces, and geometric composition.

The Japanese reference is compositional, not decorative. Do not scatter random kanji, use anime motifs, cherry-blossom clichés, a giant red sun, katana imagery, or cyberpunk styling. Do not imitate SHIORI's red/graphite palette or archive-oriented visual language.

The SAKUTEI surface language is a contemporary interpretation of Japanese editorial craft: deep ink-like backdrops, layered translucent glass, precise highlights, restrained atmospheric colour, and tactile depth. The composition should feel closer to a premium creative instrument than a settings dashboard.

Glass is structural, not decorative. Use semi-transparent panels over a quiet ambient field, thin luminous edge strokes, soft directional shadows, and a restrained top-edge highlight. Keep text contrast strong and surfaces differentiated by depth rather than by heavy borders. Let the active theme tint the ambient light and glass surfaces; do not flatten all six themes into one blue glass palette.

Use larger corner radii and deliberate spacing for primary surfaces, compact but legible controls, refined hover/pressed states, and asymmetric visual balance. Avoid opaque stacks of generic cards, harsh neon, excessive bloom, fake frosted effects that obscure text, and gradients without a compositional purpose. The result should feel richer and more modern than the reference while remaining unmistakably SAKUTEI.

## 2. Six application themes

These are themes for the SAKUTEI application UI, not Windows desktop themes. The six theme identities must remain distinct. FUJI and KOHAKU retain their established light styling. MATCHA is now a light botanical theme with its own pale sage glass treatment; it must not inherit their palette or become a generic recolor.

| Theme | Japanese | Character | Mode | Seed palette |
|---|---|---|---|---|
| SORA | 空 | Deep sky blue, calm and technical | Dark | `#111D32` · `#1C2D48` · `#294363` · `#5792C9` · `#9CCBF0` · `#EAF3FC` |
| MATCHA | 抹茶 | Botanical green, fresh and grounded | Light | `#F1F4EA` · `#E4EBD9` · `#FAFCF5` · `#526C3D` · `#A8BE91` · `#293A2A` |
| FUJI | 藤 | Wisteria and lavender, artistic and expressive | Light | `#F2EFF9` · `#E5DDF2` · `#C9B7E2` · `#A58BCA` · `#8065B0` · `#403358` |
| HINOKI | 檜 | Warm wood and amber, tactile and crafted | Dark | `#211F19` · `#302C22` · `#443B2C` · `#756044` · `#B28A59` · `#F4EEE2` |
| SUIREN | 睡蓮 | Aquatic teal, fresh and atmospheric | Dark | `#10282D` · `#194047` · `#245A60` · `#3C9693` · `#79C8B9` · `#DDF2EA` |
| KOHAKU | 琥珀 | Warm paper and muted gold, editorial | Light | `#F5F0DE` · `#EAE0BD` · `#D6C58F` · `#B89B55` · `#89733C` · `#393522` |

SORA is the default theme. Every theme is registered once in `src/theme.rs`; UI modules do not define palettes or select themes by scattered string comparisons.

## 3. Semantic color architecture

Every theme independently defines the complete token set:

| Group | Tokens |
|---|---|
| Backgrounds | `background`, `background_secondary` |
| Surfaces | `surface`, `surface_secondary`, `surface_elevated`, `surface_overlay`, `card_background` |
| Text | `text_primary`, `text_secondary`, `text_muted`, `text_disabled`, `text_on_accent` |
| Borders | `border`, `border_subtle`, `border_strong` |
| Accents | `accent`, `accent_hover`, `accent_pressed`, `accent_subtle` |
| Interaction | `selection`, `focus_ring`, `hover`, `disabled` |
| Status | `success`, `success_background`, `warning`, `warning_background`, `error`, `error_background`, `information` |

Hexadecimal values belong in the central theme registry only. Components consume semantic tokens.

Theme IDs are stable storage keys (`sora`, `matcha`, `fuji`, `hinoki`, `suiren`, `kohaku`). Existing uppercase theme-name preferences remain readable and are normalized to the stable key. Missing or invalid preferences resolve to SORA. A user selection applies the new egui style immediately and updates the existing SQLite preference.

## 4. Contrast and accessibility

The theme registry contains executable WCAG contrast checks. Normal primary, secondary, and muted text is checked against every semantic surface. Accent-button text (normal, hover and pressed), primary text on hover/selection/accent-subtle surfaces, disabled text, and success, warning, error, information, and focus combinations are checked separately.

Targets:
- Normal text: at least 4.5:1.
- Large text and essential non-text UI graphics: at least 3:1; strong component boundaries and focus outlines are checked against the workspace and adjoining surfaces.
- Focus indicators: visible against the workspace and not communicated solely by hue.
- Disabled controls: use both a disabled surface and an explicit disabled label/state; disabled text is contrast-checked as well.

Palette changes must update the contrast tests in the same change. A color that fails a required combination must not be shipped as the token for that role.

## 5. Typography

Use the platform/system font stack and the enabled system-font fallback for Japanese glyphs. Do not bundle proprietary fonts or add a large font package for decoration.

The central typography scale is compact:
- Display / primary heading: 23–25 px.
- Section heading: 15 px.
- Body: approximately 12–14 px.
- Metadata and supporting labels: approximately 9.5–11 px.

Use consistent weights and line spacing. Preserve readability at normal Windows DPI scaling.

## 6. Layout and density

The main window follows the Glisse Sidebar / Toolbar composition, translated to native egui:
- a compact native toolbar with brand identity, one theme selector, and window controls;
- one sidebar glass surface with exactly two destinations: Suggested and User Programs;
- one central content surface whose contents change with the selected destination;
- a contextual Inspector;
- a quiet, persistent workspace footer.

The sidebar is navigation, never an app launcher or list of program shortcuts. Its header and footer are fixed; only the content area may scroll when needed. There is one selected destination at a time, marked by a quiet filled row and a clear active indicator. The central content scrolls independently. The footer remains anchored and must never overlap the navigation.

For dark themes at a 1440×900 window, major panels keep at least 16 px of exterior breathing room from the viewport. The left and right glass panels use at least 22 px of internal horizontal padding; the central workspace uses at least 56 px horizontal and 46 px vertical padding. Program rows form one continuous list, with no independent card rim, a soft selected fill, 28×15 px internal padding, and at least 11 px between rows. Reduce these values proportionally only at compact widths; never collapse the outer gutters to zero.

Use one glass surface for each major region: toolbar, sidebar, inspector, and footer. The theme selector is a single native control directly on the toolbar glass, with one quiet edge and no second tray or label. Program rows are transparent parts of one continuous list; only the active row receives a restrained selection fill and marker. Do not repeat a SUGGESTED badge on every row when the page already identifies the collection.

The backdrop and panel gradients in SORA, HINOKI, and SUIREN are atmospheric, not decorative: they should be barely perceptible, with a low-contrast tonal bed and broad muted light. Avoid distinct bright corners, obvious top-to-bottom bands, saturated accent pools, or white specular streaks. The material should read through the backdrop's subtle refraction, a quiet rim, and separation from the content rather than a pronounced gradient. Do not apply these dark-only adjustments to MATCHA, FUJI, or KOHAKU.

Use a 4-point spacing rhythm: 4, 8, 12, 16, 24, and 32 px. Keep list rows consistent in height, align baselines, and use restrained corner radii. Program names are never sidebar navigation items.

## 7. Component language

Reusable native components follow Glisse's component roles:
- Sidebar menu rows with one selected destination and keyboard/click focus;
- Toolbar groups for identity, theme, and window actions;
- filled primary actions and glass secondary actions;
- context-aware Inspector surfaces;
- a central program-list scroll area and a contextual Inspector;
- concise empty states for not-yet-populated collections;
- compact status labels.

Focus, hover, pressed, selected, and disabled appearances must remain distinguishable. Essential states use both shape/border/label and color. Primary actions use the filled treatment; secondary actions remain glass. Controls are not wrapped in duplicate Glass surfaces.

## 8. Brand mark

The SAKUTEI mark uses a few vector strokes and small geometric points to suggest a garden path and carefully placed stones. It must remain legible at small sizes, without a raster dependency, seal treatment, or vermilion stamp.

## 9. Design preview

Run `cargo run -- --design-preview` to inspect the component showcase. A six-card gallery compares each theme's surfaces and accent colors side by side; the live theme picker switches the entire preview immediately. The showcase also demonstrates button variants, text inputs, focus, standard/selected/disabled surfaces, status vocabulary, empty state, and inspector sample.

All preview records are explicitly illustrative. The preview does not persist catalog data, perform search/filtering, make network requests, or start installation operations.

## 10. Native window and glass material behavior

The native Windows viewport is borderless. The branded SAKUTEI header owns window dragging, minimize, maximize/restore, close, and resize hit regions; the operating-system accent-colored titlebar chrome must not be visible.

Dark-theme glass uses a restrained, near-monochrome tonal fill, muted edge light, and softened reflections. SORA, HINOKI, and SUIREN use distinct but low-contrast ambient backdrops. Dark program rows are not individual GlassCards: they are one continuous list with a soft selected state. Floating navigation and inspector panels use the shared backdrop material with quiet theme-specific optical profiles.

FUJI and KOHAKU retain their existing light card styling and material parameters. MATCHA uses a separate sage-tinted light material path; it must not alter the FUJI or KOHAKU rendering path.

## 11. Performance rules

- Keep the existing WGPU renderer and shared egui-prismglass backdrop pipeline.
- Do not introduce WebView, Glow/OpenGL as a second renderer, image libraries, or large raster assets.
- Do not add per-card GPU blur passes; keep expensive backdrop work shared.
- Do not add continuous animation or a repaint timer for static decoration.
- Keep the brand mark and landscape illustration as small vector geometry.
- Do not allocate or rebuild theme palettes inside the frame loop.
- Reuse static interface labels through the bounded UI-thread `Arc<RichText>` cache in `src/ui.rs`; cache keys include label, size, emphasis, and semantic color. Editable input buffers remain owned by their corresponding widgets.
- Apply a theme only when the user changes it.
- Persist the selection with one preference write; do not poll SQLite from UI rendering.
- Measure Windows memory and CPU after the redesign before claiming that performance targets are met.


## 12. Scrollbar placement and theming

The central workspace list uses a solid egui scrollbar rather than a floating overlay. The solid mode reserves a dedicated lane at the right edge of the scroll area, so the handle cannot paint over program names, descriptions, or row surfaces. Keep a visible inner gap between the list content and the handle, and a modest outer margin from the container edge.

Scrollbar styling must follow the active theme. The track uses the theme's extreme_bg_color (mapped to background_secondary); the handle uses the theme's widget-state fills and corner treatment. Do not hard-code black, grey, or a single accent color for all themes. This is a component-level behavior, not a change to program-row geometry, glass materials, or the six theme palettes.
