pub mod db;

pub const APP_DISPLAY_NAME: &str = "Personal Video Knowledge Library";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_display_name_matches_desktop_product() {
        assert_eq!(APP_DISPLAY_NAME, "Personal Video Knowledge Library");
    }
}
