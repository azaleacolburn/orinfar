use crate::{
    buffer::Buffer, display::Display, global_state::GlobalState, mode::Mode, undo::UndoTree,
    utility::SplitOnce, view::View,
};
use anyhow::Result;
use ropey::Rope;
use std::path::PathBuf;

// TODO
// Eventually match from a list of `MatchCommand`s to make them easier to manage
// (this is fine for now though)

/// # Returns
/// A boolean indicating whether to break from the main program loop
pub fn match_meta_command(global_state: &mut GlobalState, display: &mut Display) -> Result<bool> {
    let (command, arg): (&[char], &[char]) = global_state.status_bar[1..]
        .split_once_a(|c| *c == ' ' || *c == '/')
        .unwrap_or_else(|| (&global_state.status_bar[1..], &[]));
    let (command, arg): (String, String) = (command.iter().collect(), arg.iter().collect());

    match command.as_str() {
        "write" | "w" => display.write()?,
        "quit" | "q" => return Ok(true),
        "wq" => {
            display.write()?;
            return Ok(true);
        }

        "unattach" | "u" => display.set_path(None),

        "load" | "l" => {
            display.load_file()?;
            let dimensions = display.dimensions.clone();
            let view = display.get_view();
            view.render(&dimensions, false, false)?;
        }

        "open" | "o" => {
            attach_buffer(&arg, display.get_view());
            display.load_file()?;

            let dimensions = display.dimensions.clone();
            let view = display.get_view();
            view.render(&dimensions, false, false)?;
        }

        "sub" | "s" => {
            let buffer = display.get_buffer_mut();
            substitute_cmd(buffer, &arg, &mut global_state.undo_tree);
        }

        "dir" | "d" => {
            if display.get_buffer().rope.len_chars() == 0 {
                print_directories(display, &mut global_state.undo_tree)?;
                return Ok(false);
            }

            // TODO New View Box

            let anchor = display.view_cursor;
            display.view_cursor = display.views.len() - 1;

            print_directories(display, &mut global_state.undo_tree)?;
            display.view_cursor = anchor;
        }

        "reg" => {
            let registers = &mut global_state.register_handler.to_string();

            if display.get_buffer().rope.len_chars() == 0 {
                display
                    .get_buffer_mut()
                    .replace_contents(registers, &mut global_state.undo_tree);
            }

            // New View Box

            let anchor = display.view_cursor;
            display.view_cursor = display.views.len() - 1;

            display
                .get_buffer_mut()
                .replace_contents(registers, &mut global_state.undo_tree);

            display.view_cursor = anchor;
        }

        "bn" | "bnext" | "bufn" | "bufnext" => {}
        "bp" | "bprev" | "bufp" | "bufprev" => {}

        n => {
            if let Ok(num) = n.parse::<usize>() {
                let buffer = display.get_buffer_mut();
                buffer.set_row(num + 1);
            } else {
                log!("Unknown Meta-Command: {}", n);
            }
        }
    }

    global_state.mode = Mode::Normal;
    global_state.status_bar.clear();

    Ok(false)
}

pub fn substitute_cmd(buffer: &mut Buffer, arg: &str, undo_tree: &mut UndoTree) {
    if arg.len() < 3 {
        return;
    }

    let substitution: Vec<&str> = arg.split('/').collect();

    if substitution.len() != 2 {
        log!(
            "Malformed substitution meta-command: {:?}. Should be in the form: s/[orig]/[new]",
            substitution
        );

        return;
    }

    let original: Vec<char> = substitution[0].chars().collect();
    let new: String = substitution[1].chars().collect();

    let idxs_of_substitution = buffer.find_occurences(&original);
    buffer.replace_text(
        &new,
        &original.iter().collect::<String>(),
        &idxs_of_substitution,
        undo_tree,
        false,
    );

    buffer.update_list_set(.., true);
    buffer.has_changed = true;
}

pub fn print_directories(view: &mut Display, undo_tree: &mut UndoTree) -> Result<()> {
    let path = PathBuf::from("./");

    let dir = std::fs::read_dir(path)?;
    let contents = dir
        .filter_map(std::result::Result::ok)
        .map(|item| {
            let mut path = item.file_name().to_string_lossy().to_string();
            path.push('\n');
            path
        })
        .collect::<String>();

    // Some issue with replacing contents that has a trailing newline
    view.get_buffer_mut()
        .replace_contents(&contents[0..contents.len() - 1], undo_tree);

    Ok(())
}

pub fn attach_buffer(arg: &str, view: &mut View) {
    let path_buf = PathBuf::from(arg.trim());

    // If we already have a file, we don't want to write the contents
    // to a new empty file
    if let Some(_path) = &view.path() {
        view.buffer.rope = Rope::new();
        view.buffer.cursor = 0;
        view.buffer.lines_for_updating = Vec::new();
        view.buffer.has_changed = true;
    }

    view.set_path(Some(path_buf));
}
