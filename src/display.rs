use crate::{buffer::Buffer, global_state::GlobalState, log, mode::Mode, view::View};
use anyhow::Result;
use crossterm::{
    cursor::{MoveTo, MoveToColumn, MoveToRow, SetCursorStyle, Show},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};
use std::io::{Write, stdout};

#[derive(Clone)]
pub struct Dimensions {
    pub width: u16,
    pub height: u16,
}

pub struct Display {
    pub views: Vec<View>,
    pub view_cursor: usize,

    pub floating: Option<View>,

    pub dimensions: Dimensions,
    pub resized: bool,
}

impl Display {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            views: vec![View::new()],
            view_cursor: 0,

            floating: None,

            dimensions: Dimensions {
                width: cols,
                height: rows,
            },
            resized: false,
        }
    }

    pub fn get_buffer_mut(&mut self) -> &mut Buffer {
        &mut self.views[self.view_cursor].buffer
    }

    pub fn get_buffer(&self) -> &Buffer {
        &self.views[self.view_cursor].buffer
    }

    pub fn get_view(&mut self) -> &mut View {
        &mut self.views[self.view_cursor]
    }

    pub fn flush(&mut self, global_state: &GlobalState, adjusted: bool) -> Result<()> {
        let view = self.views.get(self.view_cursor).unwrap_or_else(|| {
            log!("Invalid view cursor");

            &self.views[0]
        });

        view.render(&self.dimensions, adjusted, self.resized)?;

        let mut stdout = stdout().lock();
        let register = global_state.register_handler.get_curr_reg();

        let status_message = self.status_message(
            &global_state.status_bar,
            &global_state.mode,
            &global_state.chained,
            global_state.count,
            register,
        )?;
        queue!(
            stdout,
            SetForegroundColor(Color::White),
            MoveTo(0, self.dimensions.height + 1),
            Clear(ClearType::CurrentLine),
            Print(status_message)
        )?;

        // TODO Figure out what was going on here
        let (new_col, new_row) = if matches!(global_state.mode, Mode::Meta | Mode::Search) {
            (global_state.status_bar.idx(), self.dimensions.height + 1)
        } else {
            let view = &self.views[self.view_cursor];
            view.cursor_position(&self.dimensions)
        };
        queue!(stdout, MoveToColumn(new_col), MoveToRow(new_row), Show)?;

        self.resized = false;
        stdout.flush()?;

        Ok(())
    }

    pub fn set_dimensions(&mut self, new_cols: u16, new_rows: u16) {
        self.dimensions.width = new_cols;
        self.dimensions.height = new_rows;
        self.resized = true;
    }
}

pub fn cleanup() -> Result<()> {
    disable_raw_mode()?;
    execute!(
        stdout(),
        ResetColor,
        Clear(ClearType::All),
        SetCursorStyle::SteadyBlock,
        LeaveAlternateScreen
    )?;

    Ok(())
}

pub fn terminal_setup(rows: u16, cols: u16) -> Result<()> {
    let mut stdout = stdout().lock();

    execute!(
        stdout,
        EnterAlternateScreen,
        Clear(ClearType::All),
        MoveToRow(0),
        SetForegroundColor(Color::Blue),
    )?;

    // Fill entire screen with spaces with the background color
    for row in 0..rows {
        execute!(stdout, MoveTo(0, row), Print(" ".repeat(cols as usize)))?;
    }
    execute!(stdout, MoveTo(0, 0))?;
    for row in 0..rows {
        execute!(stdout, MoveTo(0, row), Print(" ".repeat(cols as usize)))?;
    }
    execute!(stdout, MoveTo(0, 0))?;
    enable_raw_mode()?;

    Ok(())
}
