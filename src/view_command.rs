use crate::display::Display;

pub struct ViewCommand<'a> {
    pub name: &'a str,
    command: fn(view: &mut Display),
}

impl<'a> ViewCommand<'a> {
    pub fn new(name: &'a str, command: fn(view: &mut Display)) -> Self {
        ViewCommand { name, command }
    }

    pub fn execute(&self, view: &mut Display) {
        (self.command)(view);
    }
}

pub fn center_viewbox_on_cursor(display: &mut Display) {
    let half_height = display.dimensions.height as usize / 2;

    let view = display.get_view();

    let row = view.buffer.get_row();
    if row < half_height {
        return;
    }

    let new_top = row - half_height;
    view.top = new_top;

    view.buffer.update_list_set(.., true);
    view.buffer.has_changed = true;
}
