use crate::command::EmulatorHandle;
use crate::panels::DisplayPanel;
use crate::panels::serial::SerialPanel;
use gpui_kit::component::dock::{DockArea, DockLayout, DockPlacement, DockSkin, panel_handle};
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use std::rc::Rc;

pub struct Workspace {
    emulator_handle: EmulatorHandle,
    dock_area: Entity<DockArea>,
    dock_skin: Rc<DockSkin>,
    serial: Entity<SerialPanel>,
}

impl Workspace {
    pub fn new(
        window: &mut Window,
        context: &mut Context<Self>,
        emulator_handle: EmulatorHandle,
    ) -> Self {
        let (dock_area, dock_skin) = DockSkin::dock_area("main-dock", Some(1), window, context);

        let display = context.new(DisplayPanel::new);
        let serial = context.new(|context| SerialPanel::new(context, emulator_handle.clone()));

        let center_layout = DockLayout::tabs().panel_view(panel_handle(display), context);

        let bottom_layout = DockLayout::tabs().panel_view(panel_handle(serial.clone()), context);

        dock_area.update(context, |area, context| {
            area.set_center(center_layout, window, context);

            area.set_dock(DockPlacement::Bottom, bottom_layout, window, context);

            area.set_dock_size(DockPlacement::Bottom, px(180.0), window, context);

            area.set_dock_collapsible(DockPlacement::Bottom, true, window, context);
        });

        Self {
            dock_area,
            dock_skin,
            emulator_handle,
            serial,
        }
    }
}

impl Workspace {
    pub fn write_serial(&self, value: u8, context: &mut Context<Self>) {
        self.serial.update(context, |serial, context| {
            serial.write(value, context);
        });
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.dock_area.clone())
    }
}
