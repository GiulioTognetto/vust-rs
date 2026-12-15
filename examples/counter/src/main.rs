use vust::prelude::*;

pub struct Counter;

#[state]
pub struct CounterState {
    count: i32,
    step: i32,
}

impl CounterState {
    pub fn increment(&mut self) {
        self.set_count(self.count + self.step);
    }

    pub fn decrement(&mut self) {
        self.set_count(self.count - self.step);
    }

    pub fn reset(&mut self) {
        self.set_count(0);
        self.set_step(1);
    }

    pub fn on_step_input(&mut self, payload: EventPayload, _ctx: &mut EventCtx) {
        if let EventPayload::Input(input) = payload {
            if let Ok(parsed) = input.value.parse::<i32>() {
                self.set_step(parsed);
            }
        }
    }
}

#[component]
impl Component for Counter {
    type State = CounterState;

    fn script(_props: Self::Props) -> Self::State {
        CounterState { count: 0, step: 1 }
    }

    fn template(state: &Self::State) -> View<Self::State> {
        view! {
            main.card {
                h1 { "Vust Counter" }
                p.readout { "Conteggio: " strong { state.count } }
                p.preview { "Prossimo passo: " (state.count + state.step) }

                div.controls {
                    button [on_click = CounterState::increment] { "+" }
                    button.secondary [on_click = CounterState::reset] { "Reset" }
                }

                label.step-box {
                    "Incremento: "
                    input [
                        r#type = "number",
                        bind_value = state.step,
                        on_input = CounterState::on_step_input,
                    ];
                }
            }
        }
    }

    fn style() -> &'static str {
        scoped_css! {
            ".card" {
                font_family: "system-ui, sans-serif",
                max_width: 340 px,
                margin: "4rem auto",
                padding: 1.5 rem,
                border_radius: 12 px,
                background: "#f3efe6",
                color: "#16130f",
                box_shadow: "0 4px 16px rgba(0, 0, 0, 0.08)",
            }
            h1 {
                margin: "0 0 1rem",
                font_size: 1.4 rem,
            }
            ".readout" {
                font_size: 1.25 rem,
                margin: "0.5rem 0",
            }
            ".preview" {
                font_size: 0.9 rem,
                opacity: 0.75,
                margin_bottom: 1.25 rem,
            }
            ".controls" {
                display: flex,
                gap: 0.5 rem,
                margin_bottom: 1 rem,
            }
            button {
                flex: 1,
                padding: "0.5rem 0.75rem",
                font_size: 1 rem,
                font_weight: 600,
                border: none,
                border_radius: 8 px,
                background: "#d45d2a",
                color: "#faf8f5",
                cursor: pointer,
            }
            "button.secondary" {
                background: "#c24e43",
            }
            ".step-box" {
                display: flex,
                align_items: center,
                justify_content: space_between,
                font_size: 0.95 rem,
            }
            input {
                width: 80 px,
                padding: "0.35rem 0.5rem",
                border_radius: 6 px,
                border: "1px solid #ccc",
            }
        }
    }
}


fn main() {
    vust::app!(Counter);
}