use gpui_kit::actions;

actions!(
    emulator,
    [
        PowerOn,
        PowerOff,
        Pause,
        Resume,
        Reset,
    ]
);

actions!(
    application,
    [
        Quit
    ]
);
