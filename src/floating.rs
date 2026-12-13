// The point of the floating view is to be a "scratch" display that is temporarily utilized by
// certain commands, such as ":dir".
//
// Initially, there will be no floating view
// Once summoned, the floating view will "float" above the current display until dismissed.
// The floating view will be the first view to be deleted when the user deletes a buffer.
//
// An empty floating window can be summoned by the user with ":floating"
//
// The buffer will be outlined by '|' and '-' characters

use crate::{
    display::{Dimensions, Display},
    view::View,
};
use anyhow::Result;
use crossterm::{cursor::MoveTo, queue, style::Print};
use std::io::StdoutLock;

impl Display {
    /// Writes the current buffer to the center of the screen as a floating buffer
    fn write_floating_buffer(
        &self,
        stdout: &mut StdoutLock,
        floating_dimensions: Dimensions,
    ) -> Result<()> {
        let Some(ref floating) = self.floating else {
            return Ok(());
        };

        let Dimensions { width, height } = floating_dimensions;

        assert!(self.dimensions.height >= height);
        assert!(self.dimensions.width >= width);

        let height_padding = self.dimensions.height - height;
        let width_padding = self.dimensions.width - width;

        let top_height_padding = height_padding / 2;
        let left_width_padding = width_padding / 2;

        let mut x = top_height_padding;

        let lines = floating
            .buffer
            .rope
            .lines()
            .zip(floating.buffer.lines_for_updating.iter())
            .enumerate()
            .skip(floating.top)
            .take(height.into());

        lines.for_each(|(line_num, (line, f))| {
            queue!(stdout, MoveTo(x, left_width_padding), Print(line)).unwrap();

            x += 1;
        });

        Ok(())
    }
}
