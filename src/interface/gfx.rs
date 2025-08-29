use crate::interface::{print, PrintOptions};

pub enum TextEffect {
    Stars,
    Planets,
    StarsAndStripes,
    Hazard,
}

impl TextEffect {
    pub fn to_str(&self) -> &'static str {
        match self {
            TextEffect::Stars => "·˚✧₊⁎⁺˳✧༚·˚✧₊⁎⁺˳✧༚·˚✧₊⁎⁺˳✧༚·˚✧₊⁎⁺˳✧༚·˚✧₊⁎⁺˳✧༚·˚✧₊⁎⁺˳✧༚",
            TextEffect::Planets => "○°°●○°°●○°°●○°°●○°°●○°°●○°°●○°°●○°°●",
            TextEffect::StarsAndStripes => "★═════════════════════════════════════════★",
            TextEffect::Hazard => "◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤◢◤",
        }
    }
}

/// Displays a space-themed graphical separator based on the selected effect
///
/// # Arguments
/// * `effect` - The effect variant to display
///
/// # Returns
/// A String containing the selected graphical effect
pub async fn display_text_effect(effect: TextEffect, options: Option<PrintOptions>) {
    let output = effect.to_str();
    print(output, options).await;
}
