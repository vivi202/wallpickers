use lightningcss::{
    bundler::{Bundler, FileProvider},
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions},
};

use std::path::PathBuf;

//Get the user supplied css, bundle and minify
pub fn preprocess_css(css_file: PathBuf) -> Result<String, String> {
    let fs = FileProvider::new();

    let mut bundler = Bundler::new(&fs, None, ParserOptions::default());

    let mut stylesheet = bundler
        .bundle(&css_file)
        .map_err(|_| "Failed to bundle".to_string())?;

    stylesheet
        .minify(MinifyOptions::default())
        .map_err(|_| "Failed to minify".to_string())?;

    let css = stylesheet
        .to_css(PrinterOptions {
            minify: true,
            ..Default::default()
        })
        .map_err(|_| "Failed to generate css".to_string())?;

    Ok(css.code)
}
