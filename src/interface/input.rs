use crate::interface::Output;
use std::io::stdin;

pub struct Input {
    /// The prompt to display.
    pub prompt: String,
    // An optional default value in case the user does not enter anything.
    pub default: Option<String>,
}

impl Input {
    /// Define the prompt that should be displayed to the user.
    ///
    /// # Arguments
    /// * `prompt` - The prompt to display.
    pub fn new(prompt: &str) -> Self {
        Input {
            prompt: prompt.to_owned(),
            default: None,
        }
    }

    pub fn with_default(mut self, default: &str) -> Self {
        self.default = Some(default.to_owned());
        self
    }

    /// Builds the prompt, waits for the user input and returns the value.
    pub fn build(self) -> String {
        let mut prompt = format!("► {}", self.prompt);
        let mut value = String::new();

        // Add default value to prompt if provided
        if let Some(default_value) = self.default {
            prompt.push_str(&format!(" (Default: {})", default_value));
            value = default_value;
        }
        Output::new(&[prompt]).build();

        let mut user_input = String::new();
        stdin()
            .read_line(&mut user_input)
            .expect("Failed to read user input.");
        let trimmed_user_input = user_input.trim().to_owned();

        if !trimmed_user_input.is_empty() {
            value = trimmed_user_input.to_owned();
        }

        Output::new(&[&format!("Welcome to the world of New Horizons, {}!", value)])
            .with_leading_newline()
            .build();
        return value;
    }
}
