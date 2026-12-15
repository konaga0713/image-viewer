///sub_window_save

use crate::image_cache::ImageCache;
use crate::app_thumbnail::ThumbnailState;
use super::SubWindow;

impl SubWindow {
    /// 画像を保存し、結果をダイアログで通知する。
    fn save_current_image(&mut self, image_cache: &mut ImageCache, thumbnail: &mut ThumbnailState, ctx: &egui::Context) {
        let result = match &self.image {
            Some(image) => image.save(&self.current_path),
            None => return,
        };

        self.save_result_message = Some(match result {
            Ok(()) => {
                // 保存後に開き直したとき、未回転の古いキャッシュを使わないよう更新する。
                if let Some(image) = self.image.as_ref() {
                    let current_image = image.current_image().clone();
                    if !image.is_animated() {
                        image_cache.insert(self.current_path.clone(), current_image.clone());
                    }
                    thumbnail.update_thumbnail(&self.current_path, &current_image, ctx);
                }
                "保存しました。".to_string()
            }
            Err(err) => format!("保存失敗：{}", err),
        });
    }

    /// 回転などによる変更がある場合は、そのまま保存する。
    /// 変更がない場合は保存確認ダイアログを表示する。
    pub fn request_save(&mut self, image_cache: &mut ImageCache, thumbnail: &mut ThumbnailState, ctx: &egui::Context) {
        let Some(image) = &self.image else {
            return;
        };

        if image.is_modified() {
            self.save_current_image(image_cache, thumbnail, ctx);
        } else {
            self.show_save_confirm = true;
        }
    }

    // ------------------------------------------------------------
    // 保存確認
    // ------------------------------------------------------------
    pub fn show_save_confirm(&mut self, ctx: &egui::Context, image_cache: &mut ImageCache, thumbnail: &mut ThumbnailState) {
        if !self.show_save_confirm {
            return;
        }

        egui::Window::new("画像保存の確認")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("この画像を保存しますか？");
                ui.horizontal(|ui| {
                    if ui.button("保存").clicked() {
                        self.save_current_image(image_cache, thumbnail, ctx);
                        self.show_save_confirm = false;
                    }
                    if ui.button("キャンセル").clicked() {
                        self.show_save_confirm = false;
                    }
                });
            });
    }

    /// 保存結果をダイアログで表示する。
    pub fn show_save_result(&mut self, ctx: &egui::Context) {
        let Some(message) = self.save_result_message.clone() else {
            return;
        };

        let mut open = true;
        let mut dismissed = false;
        egui::Window::new("保存結果")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(message);
                dismissed = ui.button("閉じる").clicked();
            });

        if !open || dismissed {
            self.save_result_message = None;
        }
    }
}
