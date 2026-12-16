use crate::actions;
use gpui_kit::{App, Menu, MenuItem};

pub fn initialize(context: &mut App) {
    let menus = vec![
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action("Quit", actions::application::Quit),
            ],
            disabled: false,
        },
        Menu {
            name: "Machine".into(),
            items: vec![
                MenuItem::action("Power off", actions::emulator::PowerOff),
                MenuItem::action("Power on", actions::emulator::PowerOn),
                MenuItem::separator(),
                MenuItem::action("Pause", actions::emulator::Pause),
                MenuItem::action("Resume", actions::emulator::Resume),
                MenuItem::separator(),
                MenuItem::action("Reset", actions::emulator::Reset),
            ],
            disabled: false,
        },
    ];

    #[cfg(target_os = "macos")]
    context.set_menus(menus);

    #[cfg(not(target_os = "macos"))]
    {
        use gpui_kit::component::GlobalState;
        GlobalState::global_mut(context)
            .set_app_menus(menus.into_iter().map(Menu::owned).collect());
    }
}
