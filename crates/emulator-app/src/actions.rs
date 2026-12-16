pub mod emulator {
    use gpui_kit::actions;

    actions!(
        emulator, 
        [PowerOn, PowerOff, Pause, Resume, Reset,]
    );
}

pub mod application {
    use gpui_kit::actions;

    actions!(application, [Quit]);
}
