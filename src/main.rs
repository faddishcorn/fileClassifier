mod gui;

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use serde::Deserialize;

#[derive(Deserialize)]
struct Rules {
    rules: HashMap<String, Vec<String>>,
}

fn classify_files(target_dir: &str, rules_content: &str) -> Result<(), String> {
    let rules: Rules = toml::from_str(rules_content).map_err(|e| e.to_string())?;

    let paths = fs::read_dir(target_dir).map_err(|e| e.to_string())?;

    for path in paths {
        let path = path.map_err(|e| e.to_string())?.path();
        if path.is_file() {
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            
            for (dir, extensions) in &rules.rules {
                if extensions.contains(&extension.to_string()) {
                    let new_dir = Path::new(target_dir).join(dir);
                    if !new_dir.exists() {
                        fs::create_dir(&new_dir).map_err(|e| e.to_string())?;
                    }
                    let new_path = new_dir.join(path.file_name().unwrap());
                    fs::rename(&path, new_path).map_err(|e| e.to_string())?;
                    break;
                }
            }
        }
    }
    Ok(())
}

fn main() {
    let app = gui::FileClassifierApp::default();
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("File Classifier", native_options, Box::new(|_cc| Box::new(app))).unwrap();
}
