use crate::editor::EditorState;

/// Deterministic GUI-level commands used by automated menu, shortcut and
/// accessibility drivers. The same commands are safe to replay in headless CI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuiAction {
    NewDocument,
    Insert(String),
    /// A typed character sequence delivered through the focused editor widget.
    Type(String),
    /// A menu item selected by its stable command identifier.
    MenuCommand(MenuCommand),
    /// A pointer click at client coordinates. Coordinates are retained in the
    /// replay trace so real-driver and headless runs exercise the same script.
    MouseClick {
        x: u32,
        y: u32,
    },
    Replace {
        query: String,
        value: String,
    },
    Undo,
    Redo,
    /// Select the entire active document before the next edit action.
    SelectAll,
    SetSelection {
        anchor: usize,
        caret: usize,
    },
    /// Typed datetime insertion at the current selection.
    InsertDateTime {
        long: bool,
        custom_format: Option<String>,
    },
    /// Toggle or set document text direction (RTL/LTR).
    SetRtl(bool),
    /// Toggle the document user read-only flag.
    ToggleReadOnly,
    /// Insert text at the caret line from the given column.
    InsertColumnText {
        column: usize,
        text: String,
    },
    /// Insert numeric column values.
    InsertColumnNumbers {
        column: usize,
        initial: i64,
        increase: i64,
        repeat: usize,
        radix: u32,
        uppercase: bool,
        leading: u8,
    },
    /// Paste a raw HTML/RTF payload over the current selection.
    PasteFormatted {
        format: String,
        payload: String,
    },
    /// Copy a URL under the caret and return it in the last clipboard result.
    CopyLink {
        caret: usize,
    },
    /// Deterministic seeded random case of the current selection.
    RandomCase {
        seed: u64,
    },
    /// Deterministic seeded random line shuffle of the current selection.
    SortLinesRandomly {
        seed: u64,
    },
    /// Sort the selected lines using the locale comparator.
    SortLinesLocale {
        descending: bool,
    },
    /// Toggle the file-system read-only attribute.
    ToggleSystemReadOnly,
    /// Set the active document language (used before autocomplete/calltip).
    SetLanguage(crate::language::Language),
    /// Start API completion at the caret.
    Autocomplete {
        caret: usize,
    },
    /// Start current-file completion at the caret.
    CurrentFileAutocomplete {
        caret: usize,
    },
    /// Start path completion at the caret.
    PathCompletion {
        caret: usize,
    },
    /// Start function call tip at the caret and optionally cycle it.
    CallTip {
        caret: usize,
        next: Option<bool>,
    },
    /// Search the current selection on the Internet, returning the URL.
    SearchInternet {
        anchor: usize,
        caret: usize,
    },
    /// Select all occurrences of a query using case/whole-word flags.
    SelectAllOccurrences {
        query: String,
        case_sensitive: bool,
        whole_word: bool,
    },
    /// Replace all occurrences with matching flags.
    ReplaceAllMatching {
        query: String,
        value: String,
        case_sensitive: bool,
        whole_word: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MenuCommand {
    New,
    Undo,
    Redo,
}

/// Observable values produced by a replay besides document changes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReplayOutput {
    pub changed: usize,
    pub clipboard: Option<String>,
    pub last_list: Option<Vec<String>>,
    pub last_call_tip: Option<String>,
    pub last_url: Option<String>,
}

/// Replay actions and return only the change count for callers that do not
/// need clipboard/completion observations.
pub fn replay(actions: &[GuiAction], editor: &mut EditorState) -> usize {
    replay_with_output(actions, editor).changed
}

pub fn replay_with_output(actions: &[GuiAction], editor: &mut EditorState) -> ReplayOutput {
    let mut output = ReplayOutput::default();
    let mut selection: Option<(usize, usize)> = None;
    for action in actions {
        match action {
            GuiAction::NewDocument => editor.new_document(),
            GuiAction::Insert(value) | GuiAction::Type(value) => {
                let end = editor.active_document().text.len();
                editor.active_document_mut().text.insert_str(end, value);
                editor.active_document_mut().dirty = true;
                output.changed += 1;
            }
            GuiAction::MenuCommand(command) => match command {
                MenuCommand::New => editor.new_document(),
                MenuCommand::Undo => editor.undo(),
                MenuCommand::Redo => editor.redo(),
            },
            GuiAction::MouseClick { .. } => {}
            GuiAction::Replace { query, value } => {
                output.changed += editor.replace_all(query, value)
            }
            GuiAction::Undo => editor.undo(),
            GuiAction::Redo => editor.redo(),
            GuiAction::SelectAll => {
                let end = editor.active_document().text.len();
                selection = Some((0, end));
            }
            GuiAction::SetSelection { anchor, caret } => {
                selection = Some((*anchor, *caret));
            }
            GuiAction::InsertDateTime {
                long,
                custom_format,
            } => {
                let (anchor, caret) = selection.unwrap_or((0, 0));
                let parts = crate::editor::DateTimeParts::now_local();
                let caret = editor.insert_datetime_now(
                    anchor,
                    caret,
                    Some(*long),
                    custom_format.as_deref(),
                    parts,
                );
                selection = Some((caret, caret));
                output.changed += 1;
            }
            GuiAction::SetRtl(rtl) => {
                editor.set_rtl(*rtl);
            }
            GuiAction::ToggleReadOnly => {
                editor.toggle_user_read_only();
            }
            GuiAction::InsertColumnText { column, text } => {
                output.changed += editor.insert_column_text(*column, text);
            }
            GuiAction::InsertColumnNumbers {
                column,
                initial,
                increase,
                repeat,
                radix,
                uppercase,
                leading,
            } => {
                output.changed += editor.insert_column_numbers(
                    *column, *initial, *increase, *repeat, *radix, *uppercase, *leading,
                );
            }
            GuiAction::PasteFormatted { format, payload } => {
                let (anchor, caret) = selection.unwrap_or((0, 0));
                if editor
                    .paste_formatted(anchor, caret, format, payload)
                    .is_some()
                {
                    output.changed += 1;
                }
            }
            GuiAction::CopyLink { caret } => {
                if let Some((url, range)) = editor.copy_link(*caret) {
                    output.clipboard = Some(url.clone());
                    selection = Some(range);
                    output.changed += 1;
                }
            }
            GuiAction::RandomCase { seed } => {
                let (anchor, caret) = selection.unwrap_or((0, 0));
                if editor.random_case_selection(anchor, caret, *seed) {
                    output.changed += 1;
                }
            }
            GuiAction::SortLinesRandomly { seed } => {
                let (anchor, caret) = selection.unwrap_or((0, 0));
                let cursors = crate::editor::CursorSet {
                    positions: vec![(anchor, caret)],
                };
                output.changed += editor.sort_lines_randomly(&cursors, *seed, false);
            }
            GuiAction::SortLinesLocale { descending } => {
                let (anchor, caret) = selection.unwrap_or((0, 0));
                let cursors = crate::editor::CursorSet {
                    positions: vec![(anchor, caret)],
                };
                output.changed += editor.sort_lines_locale(&cursors, *descending);
            }
            GuiAction::ToggleSystemReadOnly => {
                let _ = editor.toggle_system_read_only();
            }
            GuiAction::SetLanguage(language) => {
                editor.set_language(*language);
            }
            GuiAction::Autocomplete { caret } => {
                if let Some(list) = editor.api_completion_list(*caret) {
                    output.changed += 1;
                    output.last_list = Some(list.items);
                    if let Some(candidate) =
                        output.last_list.as_ref().and_then(|items| items.first())
                    {
                        if let Some(updated) = editor.accept_completion(*caret, candidate) {
                            selection = Some((updated, updated));
                        }
                    }
                }
            }
            GuiAction::CurrentFileAutocomplete { caret } => {
                if let Some(list) = editor.current_file_completion_list(*caret) {
                    output.changed += 1;
                    output.last_list = Some(list.items);
                    if let Some(candidate) =
                        output.last_list.as_ref().and_then(|items| items.first())
                    {
                        if let Some(updated) = editor.accept_completion(*caret, candidate) {
                            selection = Some((updated, updated));
                        }
                    }
                }
            }
            GuiAction::PathCompletion { caret } => {
                if let Some(list) = editor.path_completion_list(*caret) {
                    output.changed += 1;
                    output.last_list = Some(list.items);
                }
            }
            GuiAction::CallTip { caret, next } => {
                if let Some(tip) = editor.start_call_tip(*caret) {
                    output.changed += 1;
                    output.last_call_tip = Some(tip);
                    if let Some(next) = next {
                        output.last_call_tip = editor.cycle_call_tip(*next);
                    }
                }
            }
            GuiAction::SearchInternet { anchor, caret } => {
                let text = &editor.active_document().text;
                let start = (*anchor).min(*caret).min(text.len());
                let end = (*anchor).max(*caret).min(text.len());
                let word = &text[start..end];
                output.last_url = Some(EditorState::search_url(
                    &editor.search_engine,
                    Some(&editor.search_engine_custom),
                    word,
                ));
                output.changed += 1;
            }
            GuiAction::SelectAllOccurrences {
                query,
                case_sensitive,
                whole_word,
            } => {
                let mut cursors = crate::editor::CursorSet::primary(0);
                if let Some(start) = editor.active_document().text.find(query.as_str()) {
                    cursors.positions = vec![(start, start + query.len())];
                    output.changed += editor.select_all_matching_occurrences(
                        &mut cursors,
                        *case_sensitive,
                        *whole_word,
                    );
                    selection = cursors.positions.first().copied();
                }
            }
            GuiAction::ReplaceAllMatching {
                query,
                value,
                case_sensitive,
                whole_word,
            } => {
                output.changed +=
                    editor.replace_all_matching(query, value, *case_sensitive, *whole_word);
            }
        }
    }
    output
}
