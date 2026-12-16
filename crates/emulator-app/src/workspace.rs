use crate::command::EmulatorHandle;
use crate::event::EventBus;
use crate::panels::DisplayPanel;
use crate::panels::serial::SerialPanel;
use gpui_kit::component::TitleBar;
use gpui_kit::component::dock::{DockArea, DockLayout, DockPlacement, DockSkin, panel_handle};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use std::rc::Rc;

pub struct Workspace {
    emulator_handle: EmulatorHandle,
    event_bus: EventBus,

    dock_area: Entity<DockArea>,
    dock_skin: Rc<DockSkin>,

    menu_bar: Entity<AppMenuBar>,
}

impl Workspace {
    pub fn new(
        window: &mut Window,
        context: &mut Context<Self>,
        emulator_handle: EmulatorHandle,
        event_bus: EventBus,
    ) -> Self {
        let (dock_area, dock_skin) = DockSkin::dock_area("main-dock", Some(1), window, context);

        let display = context.new(DisplayPanel::new);
        let serial =
            context.new(|context| SerialPanel::new(context, emulator_handle.clone(), &event_bus));

        let center_layout = DockLayout::tabs().panel_view(panel_handle(display), context);
        let bottom_layout = DockLayout::tabs().panel_view(panel_handle(serial), context);

        dock_area.update(context, |area, context| {
            area.set_center(center_layout, window, context);

            area.set_dock(DockPlacement::Bottom, bottom_layout, window, context);
            area.set_dock_size(DockPlacement::Bottom, px(180.0), window, context);
            area.set_dock_collapsible(DockPlacement::Bottom, true, window, context);
        });

        let menu_bar = AppMenuBar::new(context);

        Self {
            emulator_handle,
            event_bus,
            dock_area,
            dock_skin,
            menu_bar,
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(TitleBar::new().child(self.menu_bar.clone()))
            .child(self.dock_area.clone())
            .child(StatusBar::new().left("left").child("center").right("right"))
    }
}
