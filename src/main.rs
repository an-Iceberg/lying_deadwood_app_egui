#![allow(clippy::needless_return)]
#![allow(mixed_script_confusables)]

use eframe::{egui::ViewportBuilder, run_native, NativeOptions};

use crate::app::App;

mod app;

fn main() -> Result<(), eframe::Error>
{
  let native_options = NativeOptions
  {
    viewport: ViewportBuilder::default()
      .with_inner_size([400.0, 300.0])
      .with_min_inner_size([300.0, 220.0]),
    ..Default::default()
  };
  return run_native("Liegende Totholzapp", native_options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

const AREA_CODE_DIGIT_COUNT: usize = 5;
