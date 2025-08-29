use crate::interface::Input;

pub fn create_player() {
    Input::new("What do they call you?")
        .with_default("Yuri")
        .build();
}
