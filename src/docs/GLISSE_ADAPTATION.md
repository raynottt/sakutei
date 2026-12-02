# Glisse adaptation for native SAKUTEI

The upstream Glisse skill targets React 18+ and DOM components. SAKUTEI is a native Rust/egui/WGPU application, so importing Glisse JSX components or adding a React runtime would violate the native application architecture. The skill is used as the design and interaction specification, translated into equivalent egui patterns.

## Component mapping

| Glisse concept | Native SAKUTEI implementation |
|---|---|
| SidebarProvider / Sidebar / SidebarMenuButton | A native left panel with four stable WorkspaceSection values and one active row |
| SidebarHeader / SidebarContent / SidebarFooter | Fixed section label, four navigation rows, anchored bottom brand/footer |
| Toolbar / ToolbarTitle / SearchField | Native title toolbar with brand mark, search, theme selector and window commands |
| Glass | Existing egui-prismglass surfaces over the generated theme backdrop |
| Button | Existing styled_button: filled for primary, glass for secondary actions |
| ScrollArea | Independent egui ScrollArea for the central content and profile selection modal |
| Inspector | Contextual right panel showing the selected program or saved profile |

## Rules applied

- The sidebar contains exactly Suggested, User Programs, Suggested Profiles, and My Profiles. Individual app names never become navigation items.
- Suggested and User Programs are separate data sources. The bundled recommendation config omits unwanted suggestions.
- Suggested Profiles remains empty until its curated content and behavior are defined.
- My Profiles stores user-created compositions in %LOCALAPPDATA%/SAKUTEI/profiles.json.
- The sidebar and central content scroll independently. The sidebar footer stays anchored.
- A single active navigation state is shown at a time.
- Glass appears over the real theme-specific ambient backdrop. Avoid nested glass wrappers around controls, multiple competing outlines, and decorative containers with no functional content.
- The primary action is filled; secondary actions use the glass treatment.
- Empty states are purposeful and honest. Saving a composition does not imply that SAKUTEI installs programs or applies Windows changes.
