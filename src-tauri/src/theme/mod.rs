pub mod hotreload;
pub mod preprocess;
use crate::AppState;

pub fn generate_css(state: &AppState) -> Result<String,String> {
    let theme_file = state.theme_dir.join("theme.css");
    preprocess::preprocess_css(theme_file)
}
