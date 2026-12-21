//! Arrange tags, groups and commands in Tag Manager.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot};

// Tag Manager layout (editor `tags`). Tenko sends only the `editor-view`
// choice, draws every tag, group and count from its own catalog and runs every
// command. These tables only order the parts and commands and choose the
// optional ones. Ids come from canvas-utils/views/workspaceEditorViews.ts.
// - tools: the header after the title, as `search`, `new-tag` and `more` (all
//   three required) and `organize`, which adds an Organize with AI button.
// - parts: `library` and `groups` are the sidebar, `tags` (the tag pills) and
//   `detail` (the tag editor) the main area, each pair in display order. All
//   four are required. `tags` takes at most one level: `group` keeps the
//   subgroup blocks, `initial` makes letter blocks, none draws one block.
//   The `groups` tools order a group's right-click menu: `occurrences`,
//   `subgroup`, `suggest`, `sort` and `sort-all`. The `tags` tools order a
//   tag's menus: `occurrences`, `rename`, `suggest` and `delete` (`rename` and
//   `delete` are required). A tool left out is not offered.
// - columns: `count` shows how many tags each sidebar row holds. Show item
//   counts in the header's More menu still wins until the counts change here.
// - compact: smaller tag pills.
// Keep `standard` first: it reproduces Tenko's own Tag Manager.

/// Tenko's header commands, in Tenko's order.
const LANE: &[Slot] = &[Slot("search", "", ""), Slot("new-tag", "", ""), Slot("more", "", "")];
/// A group's right-click menu, in Tenko's order.
const GROUP_MENU: &[Slot] = &[
    Slot("occurrences", "", ""), Slot("subgroup", "", ""), Slot("suggest", "", ""),
    Slot("sort", "", ""), Slot("sort-all", "", ""),
];
/// A tag's menus, in Tenko's order.
const TAG_MENU: &[Slot] = &[Slot("occurrences", "", ""), Slot("rename", "", ""), Slot("suggest", "", ""), Slot("delete", "", "")];

/// Tenko's own Tag Manager: Library, then Groups; the tags in subgroup blocks,
/// then the tag editor; counts in the sidebar; regular pills.
const STANDARD: EditorView = EditorView {
    compact: false,
    tools: LANE,
    columns: &[("count", "Count")],
    parts: &[
        Part::of("library", Kind::Summary),
        Part { tools: GROUP_MENU, ..Part::of("groups", Kind::Records) },
        Part { groups: &["group"], tools: TAG_MENU, ..Part::of("tags", Kind::Records) },
        Part::of("detail", Kind::Summary),
    ],
};

/// Alphabetical: the tag editor above the tags, which sit in letter blocks
/// with smaller pills.
const ALPHABETICAL: EditorView = EditorView {
    compact: true,
    parts: &[
        Part::of("library", Kind::Summary),
        Part { tools: GROUP_MENU, ..Part::of("groups", Kind::Records) },
        Part::of("detail", Kind::Summary),
        Part { groups: &["initial"], tools: TAG_MENU, ..Part::of("tags", Kind::Records) },
    ],
    ..STANDARD
};

/// Tag Manager's arrangement for one `editor-view` choice. An unknown choice
/// keeps Tenko's layout, and an editor this package does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("tags", "alphabetical") => Some(&ALPHABETICAL),
        ("tags", _) => Some(&STANDARD),
        _ => None,
    }
}

export_workspace!(view = editor_view);
