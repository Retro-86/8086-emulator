use crate::event::{Event, EventBus, MachineState};
use gpui_kit::{
    App, Context, Fill, IntoElement, ParentElement, Render, Styled, Task, Window, div, px, rgb,
    text,
};

#[derive(Copy, Clone)]
enum IndicatorColor {
    GREEN,
    YELLOW,
    RED,
}

impl Into<Fill> for IndicatorColor {
    fn into(self) -> Fill {
        match self {
            IndicatorColor::GREEN => rgb(0x22c55e).into(),
            IndicatorColor::YELLOW => rgb(0xf5d419).into(),
            IndicatorColor::RED => rgb(0xd10d0b).into(),
        }
    }
}

impl From<MachineState> for IndicatorColor {
    fn from(machine: MachineState) -> Self {
        match machine {
            MachineState::PoweredOff => IndicatorColor::RED,
            MachineState::Running => IndicatorColor::GREEN,
            MachineState::Paused => IndicatorColor::YELLOW,
        }
    }
}

pub struct MachineStateIndicator {
    color: IndicatorColor,
    _event_task: Task<()>,
}

impl MachineStateIndicator {
    pub fn new(context: &mut Context<MachineStateIndicator>, event_bus: EventBus) -> Self {
        let mut subscription = event_bus.subscribe();

        let event_task = context.spawn(async move |this, context| {
            while let Ok(event) = subscription.recv().await {
                if let Event::MachineStateChanged(machine_state) = event {
                    if this
                        .update(context, |indicator, context| {
                            indicator.set_state(machine_state);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        });

        Self {
            color: IndicatorColor::RED,
            _event_task: event_task,
        }
    }

    pub fn set_state(&mut self, state: MachineState) {
        self.color = state.into();
    }
}

impl Render for MachineStateIndicator {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .relative()
                    .top(px(-3.0))
                    .text_size(px(16.0))
                    .child(text!("state")),
            )
            .child(
                div()
                    .w(px(10.0))
                    .h(px(10.0))
                    .rounded_full()
                    .flex_shrink_0()
                    .bg(self.color.clone()),
            )
    }
}
