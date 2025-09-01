use chrono::{DateTime, TimeZone};
use eframe::{egui::{widgets, CentralPanel, Grid, MenuBar, Slider, TopBottomPanel, ViewportCommand}, CreationContext};
use polars::frame::DataFrame;

use crate::AREA_CODE_DIGIT_COUNT;

#[derive(Default, Clone)]
pub struct App
{
  label: String,

  area_code: u32,
  area_code_input: String,
  sub_area_code: u32,
  starting_date: String,
  team: Vec<String>,
  piece_id: u32,
  part_id: Option<u16>,
  species: u16,
  d1_max: Option<f32>,
  d2_max: Option<f32>,
  azimax: u16,
  distmax: f32,
  d1_min: Option<f32>,
  d2_min: Option<f32>,
  azimin: u16,
  distmin: f32,
  decay: u8,
  length: f32,
  kronentotholz: bool,
  fungi: bool,
  ref_tree_id: u32,
  former_tree_id: Option<u32>,
  comments: String,
  data: DataFrame
}

impl App
{
  pub fn new(cc: &CreationContext<'_>) -> Self
  {
    return Default::default();
  }
}

impl eframe::App for App
{
  fn update(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame)
  {
    TopBottomPanel::top("top_panel")
      .show(ctx, |ui|
      {
        MenuBar::new()
          .ui(ui, |ui|
          {
            ui.menu_button("File", |ui|
            {
              if ui.button("Quit").clicked()
              { ctx.send_viewport_cmd(ViewportCommand::Close); }
            });
            widgets::global_theme_preference_buttons(ui);
          });
      });

    CentralPanel::default()
      .show(ctx, |ui|
      {
        ui.heading("Liegende Totholzapp");
        Grid::new("central_grid")
          .show(ui, |ui|
          {
            ui.label("Area code:");
            if ui.text_edit_singleline(&mut self.area_code_input).changed()
            {
              if self.area_code_input.len() > AREA_CODE_DIGIT_COUNT
              { self.area_code_input.truncate(AREA_CODE_DIGIT_COUNT); }
              match self.area_code_input.parse::<u32>()
              {
                Ok(n) => { dbg!(n); }
                Err(_) => self.area_code_input.clear(),
              }
            }
            ui.end_row();

            ui.horizontal(|ui|
            {
              ui.label("same");
              ui.separator();
              ui.label("cell");
            });
          });

        ui.separator();
        ui.separator();
        ui.horizontal(|ui|
        {
          ui.label("write something:");
          ui.text_edit_singleline(&mut self.label);
        });
        ui.separator();
        ui.label(self.label.clone());
        ui.menu_button("atoms", |ui|
        {
          ui.label("hello");
          ui.label("text");
          ui.label("string");
        });
      });
  }
}
