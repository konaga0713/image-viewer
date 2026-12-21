//app_ui

use std::path::PathBuf;
use eframe::egui;

use crate::app::MyApp;
use crate::image_property::ImageProperty;

// サムネイル表示枠
const THUMBNAIL_FRAME_SIZE: egui::Vec2 = egui::vec2(160.0, 120.0);
// 1個のサムネイルに必要な幅
const THUMBNAIL_ITEM_WIDTH: f32 = 170.0;

impl eframe::App for MyApp {
    // --- サブウィンドウの描画・管理 ---
    // メイン画面が閉じられると、アプリケーション全体が終了しすべてのサブ画面も自動消去されます
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        let ctx = ui.ctx().clone();
        // バックグラウンドで完成したサムネイルを受け取る
        self.thumbnail.update_results(&ctx);
        // サブウィンドウ
        self.show_sub_windows(&ctx);
        // 上部パネル
        self.show_top_panel(ui);
        self.show_settings_window(&ctx);
        // 左ペイン
        self.show_left_panel(ui);
        // 画像一覧
        self.show_image_panel(ui, &ctx);
        // プロパティ表示
        self.show_property(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.save();
    }
}

impl MyApp {
    fn show_sub_windows(&mut self, ctx: &egui::Context) {
        let plugin_mgr = &self.plugin_mgr;
        let image_cache = &mut self.image_cache;
        let thumbnail = &mut self.thumbnail;

        self.sub_windows.retain_mut(|sub_win| {
            let mut keep_open = true;

            // タイトルバーの文字化けを防ぐためファイル名のみ取得
            let filename = sub_win
                .current_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();    

            let viewport_builder = egui::ViewportBuilder::default()
                .with_resizable(true)
                .with_title(format!("Sub Window - {}", filename));

            #[cfg(target_os = "windows")]
            {
                // Windowsでは、サブウィンドウのタイトルバーにファイル名を表示するために、ViewportBuilderを使用してサブウィンドウを作成します。
                // ただし、Windowsでは、ViewportBuilderを使用すると、サブウィンドウが閉じられたときに自動的に削除されないため、retain_mutでサブウィンドウを保持する必要があります。
                ctx.show_viewport_immediate(
                    sub_win.id,
                    viewport_builder,
                    |sub_ui, class| {
                        if class == egui::ViewportClass::EmbeddedWindow {
                            return;
                        }
                        sub_win.ui(sub_ui, plugin_mgr, image_cache, thumbnail);
                        if sub_ui.ctx().input(|i| i.viewport().close_requested()) {
                            keep_open = false;
                        }
                    },
                );
            }
            #[cfg(not(target_os = "windows"))]
            {               

                egui::Window::new(format!(
                    "Sub Window - {}",
                    filename
                ))
                .open(&mut keep_open)
                .show(ctx, |ui| {
                    sub_win.ui(
                        ui,
                        plugin_mgr,
                        image_cache,
                        thumbnail,
                    );
                });
            }
                keep_open
        });
    }

    // --- メイン画面 GUI ---
    fn show_top_panel(&mut self, ui: &mut egui::Ui) {
        
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("フォルダを開く").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.thumbnail.generation += 1;
                        self.thumbnail.loading.clear();
                        self.change_current_dir(path);
                    }
                }
                if ui.button("設定").clicked() {
                    self.show_settings = true;
                }
                ui.label(format!("現在地: {}", self.current_dir.display()));
                ui.separator();
                ui.checkbox(&mut self.auto_fit_option, "新規サブ画面の自動縮小をデフォルトにする");
            });
        });
    }

    // 左右ペイン構成
    fn show_left_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("left_panel")
            .resizable(true)
            .default_size(self.config.tree_width)
            .size_range(egui::Rangef::new(150.0, 800.0))
            .show(ui, |ui| {
                self.config.tree_width = ui.available_width();
                ui.heading("フォルダ");

                let current_dir = self.current_dir.clone();
                let tree_root = Self::get_tree_root(&current_dir);

                if let Some(path) = self.folder_tree.ui(ui) {
                    self.change_current_dir(path);
                }
                
            });
    }

    fn show_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }

        egui::Window::new("設定")
            .open(&mut self.show_settings)
            .show(ctx, |ui| {
                let response = ui.checkbox(&mut self.config.log_enabled, "ログフォルダを作成する");
                if response.changed() {
                    match crate::app_log::configure(self.config.log_enabled) {
                        Ok(()) => self.config.save(),
                        Err(err) => {
                            self.config.log_enabled = false;
                            let _ = crate::app_log::configure(false);
                            ui.label(format!("ログ設定に失敗しました： {}", err));
                    }
                }
            }

            ui.label("実行ファイルと同じ場所のLogフォルダに月別ログを追記します。");
        });
    }

    fn show_image_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context,) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("画像");

            let available_width = ui.available_width();
            // 横に何個並べられるか
            let columns = ((available_width / THUMBNAIL_ITEM_WIDTH).floor() as usize).max(1);

            let row_count = self.image_files.len().div_ceil(columns);
            let scroll_to_top = self.thumbnail.scroll_to_top;

            let row_height = THUMBNAIL_FRAME_SIZE.y + 20.0 + ui.spacing().item_spacing.y;
            let mut scroll_area = egui::ScrollArea::vertical();
            if scroll_to_top{
                // 保存済みのスクロール位置を明示的に先頭へ戻す。
                scroll_area = scroll_area.vertical_scroll_offset(0.0);
            }
            scroll_area.show_rows(ui, row_height, row_count, |ui, rows|{
                for row_index in rows {
                    let start = row_index * columns;
                    let end = (start + columns).min(self.image_files.len());
                    let row = &self.image_files[start..end].to_vec();
                    ui.horizontal(|ui | {
                        for path in row {
                            self.show_thumbnail(ui, &path, ctx,);
                        }
                    });
                }
            });

            if scroll_to_top {
                self.thumbnail.scroll_to_top = false;
            }
        });
    }

    fn show_thumbnail(&mut self, ui:&mut egui::Ui, path: &PathBuf, ctx: &egui::Context) {
        let selected = self.selected_file.as_ref() == Some(path);

        ui.vertical(|ui| {
            if let Some(texture) = self.thumbnail.textures.get(path) {
                // サムネイル枠
                let image_size = texture.size_vec2();

                let scale = (THUMBNAIL_FRAME_SIZE.x / image_size.x)
                    .min(THUMBNAIL_FRAME_SIZE.y / image_size.y)
                    .min(1.0);
                let display_size = image_size * scale; 
                
                let image_response = 
                    ui.allocate_ui_with_layout(
                        THUMBNAIL_FRAME_SIZE,
                        egui::Layout::centered_and_justified(
                            egui::Direction::LeftToRight,),
                            |ui| {
                                ui.add(
                                    egui::Image::new(texture)
                                        .fit_to_exact_size(display_size)
                                        .sense(egui::Sense::click())
                                )
                            },    
                    ).inner;

                // ファイル名
                Self::show_thumbnail_filename(ui, path);

                // シングルクリック
                if image_response.clicked() {
                    self.selected_file = Some(path.clone());
                }

                // ダブルクリック
                if image_response.double_clicked() {

    // println!(
    //     "[DOUBLE_CLICK] path={:?}, rect={:?}",
    //     path,
    //     image_response.rect
    // );
    
                    self.open_image(
                        &path,
                        &ctx,
                    );    
                }

                // ====================================================
                // 右クリックメニュー
                // ====================================================
                image_response.context_menu(|ui| {
                    if ui.button("開く").clicked() {
                        self.open_image(&path, ctx);
                        ui.close();
                    }
                    if ui.button("ほかのプログラムで開く").clicked() {
                        Self::open_with_program(path);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("プロパティ").clicked() {
                        // println!(
                        //     "[OPEN_WITH] path={:?}",
                        //     path
                        // );

                        self.property_path = Some(path.clone());
                        self.show_property = true;
                        ui.close();
                    }
                });
            } else if self.thumbnail.loading.contains(path) {
                // 読み込み中
                ui.allocate_ui(
                    THUMBNAIL_FRAME_SIZE,
                    |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.spinner();
                        });
                    },
                );
            } else {
                // 失敗枠そのものにクリック領域を割り当てる。
                let (rect, response) = ui.allocate_exact_size(THUMBNAIL_FRAME_SIZE, egui::Sense::click());
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "読込失敗",
                    egui::TextStyle::Body.resolve(ui.style()),
                    ui.visuals().text_color(),
                );
                response.context_menu(|ui| {
                    if ui.button("ほかのプログラムで開く").clicked() {
                        Self::open_with_program(path);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("プロパティ").clicked() {
                        self.property_path = Some(path.clone());
                        self.show_property = true;
                        ui.close();
                    }
                });
                Self::show_thumbnail_filename(ui, path);
            }
        });
    }   

    fn get_display_image_files(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter(|path| {
                path.is_file() && self.plugin_mgr.can_decode(path)
            })
            .cloned()
            .collect()
    }

    fn open_with_program(path: &std::path::Path) {
        #[cfg(target_os = "windows")]
        if let Err(err) = crate::windows_shell::open_with(path) {
            eprintln!("[OPEN_WITH] error: {err}");
        }

        #[cfg(target_os = "linux")]
        if let Err(err) = std::process::Command::new("xdg-open").arg(path).spawn() {
            eprintln!("[OPEN_WITH] error: {err}");
        }
    }

    fn show_thumbnail_filename(ui: &mut egui::Ui, path: &PathBuf) {
        ui.add_sized(
            [THUMBNAIL_FRAME_SIZE.x, 20.0],
            egui::Label::new(
                path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
            )
            .truncate(),
        );
    }

    fn open_image(&mut self, path: &PathBuf, ctx: &egui::Context,) {
        self.selected_file = Some(path.clone());
        self.open_sub_window(path.to_path_buf(), ctx);
    }

    fn show_property(&mut self, ctx: &egui::Context,) {
        if self.show_property {
            if let Some(path) = &self.property_path {
                ImageProperty::show(
                    ctx,
                    path,
                    &mut self.show_property,
                );
            }
        }
    }

    pub fn get_tree_root(path: &PathBuf) -> PathBuf {
        path.ancestors()
            .last()
            .map(PathBuf::from)
            .unwrap_or_else(|| path.to_path_buf())
    }

    fn change_current_dir(&mut self, path: PathBuf) {
        if self.current_dir == path {
            return;
        }
        self.current_dir = path.clone();
        self.config.last_folder = Some(path.clone());

        let tree_root = Self::get_tree_root(&path);

        self.folder_tree.set_current_path(tree_root, path);

        self.selected_file = None;
        self.refresh_files();
    }
}

