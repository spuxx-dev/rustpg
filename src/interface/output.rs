use std::{thread::sleep, time::Duration};

/// Handles outputting content to the console.
pub struct Output {
    // The lines to output.
    lines: Vec<String>,
    /// How much the output should be delayed. Defaults to 500ms.
    delay: Duration,
}

impl Output {
    /// Define the text that should be printed to the console.
    ///
    /// # Arguments
    /// * `lines` - Slice of strings to print.
    ///
    /// # Examples
    /// ```
    /// // With string literals
    /// Output::new(&["Line 1", "Line 2"]).build().await;
    ///
    /// // With a single line
    /// Output::new(&["Just one line"]).build().await;
    /// ```
    pub fn new<S: AsRef<str>>(lines: &[S]) -> Self {
        let lines = lines.iter().map(|s| s.as_ref().to_string()).collect();

        Output {
            lines,
            delay: Duration::from_millis(500),
        }
    }

    /// Adds a custom delay after which the text is printed.
    /// By default, printing will be delayed by 500 milliseconds.
    ///
    /// # Arguments
    /// * `milliseconds` - The number of milliseconds by which the printing should be delayed.
    pub fn with_delay(mut self, milliseconds: u64) -> Self {
        self.delay = Duration::from_millis(milliseconds);
        self
    }

    /// Adds a newline before the content.
    pub fn with_leading_newline(mut self) -> Self {
        self.lines.insert(0, String::new());
        self
    }

    /// Adds a newline after the content.
    pub fn with_trailing_newline(mut self) -> Self {
        self.lines.push(String::new());
        self
    }

    /// Prints all lines and returns them.
    pub fn build(self) -> Vec<String> {
        sleep(self.delay);
        for line in &self.lines {
            println!("{}", line);
        }
        return self.lines;
    }
}

#[cfg(test)]
mod tests {
    use tokio::test;

    use crate::interface::Output;

    #[test]
    async fn it_should_return_all_lines() {
        let lines = ["Line 1", "Line 2"];
        let expected = ["Line 1", "Line 2"];
        let actual = Output::new(&lines).build();
        assert_eq!(actual, expected);
    }
}
