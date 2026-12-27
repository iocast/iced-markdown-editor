# Changelog

All notable changes to this project are documented in this file.
Format: Keep a Changelog (https://keepachangelog.com), versioning: Semantic Versioning (https://semver.org).

## [Unreleased]

### Added
- Arabic, Hebrew, Hindi, Chinese and other scripts are displayed and edited correctly, with the fonts of the system where the bundled ones lack characters
- Input methods: the text being composed appears in the document

### Changed
- The default features of `iced` are no longer switched on; the application chooses the renderer

## [0.5.0] - 2026-11-19

### Added
- Read-only documents: `EditorState::read_only` / `set_read_only`, to show Markdown rather than edit it. No toolbar or caret; text can be selected and copied, a click follows a link, the context menu only offers copying, and keys the editor does not use go to the application (needs `markdown-editor-core` with read-only support)
- `markdown_editor(..).height(Length::Shrink)`: the editor is as tall as the document and the bars, for a scrolling parent

### Changed
- The mouse wheel goes to the parent when the document fits the page, so a scrolling parent scrolls

## [0.4.1] - 2026-11-18

### Fixed
- Dragging a selection to the edge of the view now scrolls along

## [0.4.0] - 2026-11-18

### Changed
- **Breaking:** the document, Markdown, layout and editing logic moved to the new `markdown-editor-core` crate, which is shared with `frust-markdown-editor`. `EditorState` dereferences to its `EditorCore`
- **Breaking:** `BlockRenderer::draw` receives the core's `extension::Frame` instead of Iced's canvas frame
- **Breaking:** `Palette`, `highlight::Color` and `KeyBinding` use the core's `Color`, `Key` and `Modifiers`; `color_from_iced` converts an Iced colour
- **Breaking:** `EditorStyle::from_theme` needs the `FromTheme` trait in scope, and `ImageRejection::message` needs `ImageRejectionMessage`
- Images are decoded when they are loaded; an image that cannot be decoded is no longer shown

## [0.3.3] - 2026-11-07

### Fixed
- A double click sometimes selected only part of a word, when the mouse moved slightly during the click; dragging after a double or triple click now extends the selection by whole words or paragraphs

## [0.3.2] - 2026-11-07

### Added
- Right-click context menu: with a selection it offers cut, copy, paste, bold, italic, strikethrough, code and link; with the caret in a table it offers inserting rows above / below and columns left / right, deleting the row, column or table, and column alignment. Right-clicking outside the selection moves the caret first; `markdown_editor(..).context_menu(false)` turns the menu off
- "Link…" in the context menu opens a link dialog in the middle of the editor, as in word processors: text to display and address, OK / Cancel and Remove link; `Enter` applies, `Escape` cancels, `Tab` switches fields

## [0.3.1] - 2026-10-16

### Added
- The toolbar, link bar and status bar are available in English, German, French, Spanish and Italian: `Language` (`EditorState::language`, `set_language`, `current_language`); `Language::from_tag` maps a locale such as `de-CH` to a language
- `ImageRejection::message` gives the rejection reason as a translated sentence for the user

### Changed
- The status bar uses the singular for one item, e.g. "1 word" instead of "1 words"

### Fixed
- `End` sometimes stopped a few characters before the end of the line

## [0.3.0] - 2026-10-11

### Added
- GFM tables: import and export with column alignment (also inside lists and block quotes), shown with borders and a shaded header row
- Table editing: `Command::InsertTable`, `InsertRow`, `InsertColumn`, `DeleteRow`, `DeleteColumn`, `DeleteTable` and `SetColumnAlign` (new `ColumnAlign` type), with toolbar buttons
- In a table `Tab` / `Shift+Tab` move between cells (adding a row after the last cell) and `Enter` moves to the cell below; typing `| a | b |` and pressing `Enter` creates a table
- `Formatting::table` and `Formatting::column_align`
- `Features` (`EditorState::features`, `set_features`) switches tables, task lists and strikethrough on or off at runtime; `Features::COMMONMARK` gives plain CommonMark, and `Features::allows` helps hide commands in a custom toolbar
- `BlockRenderer` trait (`EditorState::block_renderer`, `extension` module) draws fenced code blocks of chosen languages, e.g. formulas or diagrams, while the caret is elsewhere; the Markdown is unchanged

## [0.2.6] - 2026-10-10

### Added
- WYSIWYG CommonMark editor widget for iced 0.14 with the GFM extensions strikethrough and task lists; round trip tested against all 652 examples of the CommonMark 0.31.2 spec
- Word-processor page layout (A4, Letter, custom sizes and margins) or full width
- Formatting toolbar, keyboard shortcuts and Word-style autoformat
- Nested lists, task lists with clickable checkboxes, block quotes and code blocks
- Markdown source mode on the same pages as the WYSIWYG view
- Zoom, undo / redo and clipboard support
- The editor scrolls itself (mouse wheel, Shift+wheel, draggable scrollbars, keyboard) and only draws the visible part of the document
- Optional `syntect` feature: `SyntectHighlighter` for syntax highlighting in code blocks
- Optional `images` feature: display images, and paste, drop or insert them; `ImageSettings` rejects, embeds (`data:` URLs) or delegates them to the app
- Web support (WebAssembly), with a web example and a Zola website with a live demo
- Examples: `editor`, `minimal`, `images_folder`, `images_embed`, `images_upload`, `images_insert`
- Minimum Rust version 1.88

[unreleased]: https://github.com/iocast/iced-markdown-editor/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/iocast/iced-markdown-editor/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/iocast/iced-markdown-editor/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/iocast/iced-markdown-editor/compare/v0.3.3...v0.4.0
[0.3.3]: https://github.com/iocast/iced-markdown-editor/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/iocast/iced-markdown-editor/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/iocast/iced-markdown-editor/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/iocast/iced-markdown-editor/compare/v0.2.6...v0.3.0
[0.2.6]: https://github.com/iocast/iced-markdown-editor/releases/tag/v0.2.6
