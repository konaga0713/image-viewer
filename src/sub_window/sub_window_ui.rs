///sub_window_ui
use std::sync::Arc;

use crate::plugin::PluginManager;
use crate::image_property::ImageProperty;
use crate::image_cache::ImageCache;
use crate::app_thumbnail::ThumbnailState;

use super::SubWindow;

impl SubWindow {

    pub fn ui(
        &mut self, 
        ui: &mut egui::Ui,
        plugin_mgr: &Arc<crate::plugin::PluginManager>,
        image_cache: &mut ImageCache,
        thumbnail: &mut ThumbnailState,
    )  {
        let ctx = ui.ctx().clone();
        let initial_position_changed = self.position_window_at_screen_top(&ctx);
        // 画像読込結果
        self.process_image_loading(&ctx, image_cache);

        if self.resize_pending && self.initial_position_set && !initial_position_changed {
            self.resize_pending = false;
            self.resize_window_to_image(&ctx);
        }

        // キーボード操作
        self.handle_keyboard(&ctx, plugin_mgr, image_cache, thumbnail);

        // 上部メニュー
        self.show_top_panel(ui, &ctx, plugin_mgr, image_cache, thumbnail);

        // 画像表示
        self.show_image_area(ui, &ctx);

        // プロパティ
        self.show_property(&ctx);

        // 保存確認
        self.show_save_confirm(&ctx, image_cache, thumbnail);
        self.show_save_result(&ctx);
        
    }

    // ------------------------------------------------------------
    // TOP画面
    // ------------------------------------------------------------
    fn show_top_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, plugin_mgr: &Arc<PluginManager>, image_cache: &mut ImageCache, thumbnail: &mut ThumbnailState) {
        egui::Panel::top("sub_top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.fit_to_screen, "画面に合わせて自動縮小");
                ui.label(format!("拡大率: {:.0}%", self.display_scale * 100.0));
                ui.label(format!(" ( {} / {} )", self.image_index + 1, self.directory_files.len()));

                if self.loading {
                    ui.spinner();
                    ui.label("Loading...");
                }    
            });
            self.show_image_menu(ui, ctx, plugin_mgr, image_cache, thumbnail);
        });
    }

    // ------------------------------------------------------------
    // メニュー画面
    // ------------------------------------------------------------
    fn show_image_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, plugin_mgr: &Arc<PluginManager>, image_cache: &mut ImageCache, thumbnail: &mut ThumbnailState) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("画像", |ui| {
                if ui.button("左回転 ctrl + ←").clicked() {
                    self.do_rotate_left(&ctx);
                    ui.close();
                }
                if ui.button("右回転 ctrl + →").clicked() {
                    self.do_rotate_right(&ctx);
                    ui.close();
                }
                if ui.button("Top画像 ctrl + t").clicked() {
                    self.move_to_image(0, &ctx, plugin_mgr, image_cache,);
                    ui.close();
                }
                if ui.button("Bottom画像 ctrl + b").clicked() {
                    if !self.directory_files.is_empty() {
                        let last = self.directory_files.len()-1;
                        self.move_to_image(last, &ctx, plugin_mgr, image_cache,);
                    }
                    ui.close();
                }
                ui.separator();

                if ui.button("画像保存 ctrl + s").clicked() {
                    // println!("画像保存");

                    self.request_save(image_cache, thumbnail, ctx);
                    ui.close();
                }

                if ui.button("プロパティ").clicked() {
                    self.show_property = true;
                    ui.close();
                }

            });
            if ui.button("拡大").on_hover_text("画像を拡大（最大8倍）").clicked() {
                let base_scale = ( self.display_scale  / self.zoom_scale).max(f32::EPSILON);

                let next_display_scale = if self.display_scale  < 1.0 {
                    1.0 
                } else {
                    (self.display_scale * 2.0).min(8.0)
                };

                self.zoom_scale = next_display_scale / base_scale;
                ctx.request_repaint();
            }

            if ui.button("縮小").on_hover_text("画像を縮小（最小1/8倍）").clicked() {
                let base_scale = ( self.display_scale  / self.zoom_scale).max(f32::EPSILON);

                let next_display_scale = (self.display_scale / 2.0).max(0.125);
  
                self.zoom_scale = next_display_scale / base_scale;
                ctx.request_repaint();
            }
        });
    }

    // ------------------------------------------------------------
    // 画像表示エリア（原寸・自動縮小・左上基準）
    // ------------------------------------------------------------
    fn show_image_area(&mut self, ui: &mut egui::Ui, ctx: &egui::Context,) {

        egui::CentralPanel::default().show(ui, |ui| {
            self.update_animation(ctx);
            self.show_texture(ui, ctx);
        });
    }

    // ------------------------------------------------------------
    // プロパティ表示
    // ------------------------------------------------------------
    fn show_property(&mut self, ctx: &egui::Context){
        if self.show_property {
            ImageProperty::show(
                &ctx,
                &self.current_path,
                &mut self.show_property,
            );
        }
    }

}