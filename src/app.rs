use base64::{engine::general_purpose::STANDARD as B64, Engine};
use eframe::egui;

use crate::{crypto, file_ops};


#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Strings,
    Files,
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Encrypt,
    Decrypt,
}


#[derive(Clone)]
enum Status {
    None,
    Success(String),
    Error(String),
}


pub struct CryptoApp {
    tab: Tab,
    mode: Mode,
    password: String,
    show_password: bool,
    status: Status,

    input_text: String,
    output_text: String,

    input_file_path: String,
    output_file_path: String,

    is_processing: bool,
}

impl Default for CryptoApp {
    fn default() -> Self {
        Self {
            tab: Tab::Strings,
            mode: Mode::Encrypt,
            password: String::new(),
            show_password: false,
            status: Status::None,
            input_text: String::new(),
            output_text: String::new(),
            input_file_path: String::new(),
            output_file_path: String::new(),
            is_processing: false,
        }
    }
}

impl CryptoApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn encrypt_string(&mut self) {
        if self.input_text.is_empty() {
            self.status = Status::Error("Введите текст для шифрования".into());
            return;
        }
        if self.password.is_empty() {
            self.status = Status::Error("Введите пароль".into());
            return;
        }

        match crypto::encrypt(self.input_text.as_bytes(), &self.password) {
            Ok(encrypted) => {
                self.output_text = B64.encode(&encrypted);
                self.status = Status::Success(format!(
                    "Зашифровано: {} → {} символов",
                    self.input_text.len(),
                    self.output_text.len()
                ));
            }
            Err(e) => {
                self.status = Status::Error(e.to_string());
            }
        }
    }

    fn decrypt_string(&mut self) {
        if self.input_text.is_empty() {
            self.status = Status::Error("Введите зашифрованный текст (Base64)".into());
            return;
        }
        if self.password.is_empty() {
            self.status = Status::Error("Введите пароль".into());
            return;
        }

        match B64.decode(self.input_text.trim()) {
            Ok(bytes) => match crypto::decrypt(&bytes, &self.password) {
                Ok(decrypted) => {
                    self.output_text = String::from_utf8_lossy(&decrypted).to_string();
                    self.status = Status::Success("Успешно расшифровано!".into());
                }
                Err(e) => {
                    self.status = Status::Error(e.to_string());
                }
            },
            Err(e) => {
                self.status = Status::Error(format!("Невалидный Base64: {}", e));
            }
        }
    }

    fn process_file(&mut self) {
        if self.input_file_path.is_empty() {
            self.status = Status::Error("Выберите файл".into());
            return;
        }
        if self.password.is_empty() {
            self.status = Status::Error("Введите пароль".into());
            return;
        }

        let output = if self.output_file_path.is_empty() {
            file_ops::default_output(&self.input_file_path, self.mode == Mode::Encrypt)
        } else {
            self.output_file_path.clone()
        };

        self.is_processing = true;

        let result = match self.mode {
            Mode::Encrypt => file_ops::encrypt_file(&self.input_file_path, &output, &self.password),
            Mode::Decrypt => file_ops::decrypt_file(&self.input_file_path, &output, &self.password),
        };

        self.is_processing = false;

        match result {
            Ok(info) => {
                self.output_file_path = info.output_path.clone();
                let action = if self.mode == Mode::Encrypt {
                    "Зашифрован"
                } else {
                    "Расшифрован"
                };
                self.status = Status::Success(format!(
                    "{}: {} ({} → {} байт)\nСохранён: {}",
                    action,
                    self.input_file_path,
                    info.input_size,
                    info.output_size,
                    info.output_path
                ));
            }
            Err(e) => {
                self.status = Status::Error(e.to_string());
            }
        }
    }

    fn pick_input_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Выберите файл")
            .pick_file()
        {
            self.input_file_path = path.display().to_string();
            self.output_file_path =
                file_ops::default_output(&self.input_file_path, self.mode == Mode::Encrypt);
        }
    }

    fn pick_output_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Сохранить как")
            .save_file()
        {
            self.output_file_path = path.display().to_string();
        }
    }

    fn draw_password_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("🔑 Пароль:");
            if self.show_password {
                ui.text_edit_singleline(&mut self.password);
            } else {
                let mut masked = self.password.clone();
                let response = ui.add(
                    egui::TextEdit::singleline(&mut masked).password(true),
                );
                if response.changed() {
                    self.password = masked;
                }
            }
            if ui
                .button(if self.show_password { "🙈" } else { "👁" })
                .on_hover_text("Показать/скрыть пароль")
                .clicked()
            {
                self.show_password = !self.show_password;
            }
        });
    }

    fn draw_status(&self, ui: &mut egui::Ui) {
        match &self.status {
            Status::None => {}
            Status::Success(msg) => {
                ui.separator();
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(30, 70, 30))
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui: &mut egui::Ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(100, 255, 100),
                            format!("✅ {}", msg),
                        );
                    });
            }
            Status::Error(msg) => {
                ui.separator();
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(70, 30, 30))
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui: &mut egui::Ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(255, 100, 100),
                            format!("❌ {}", msg),
                        );
                    });
            }
        }
    }

    fn draw_strings_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Режим:");
            ui.selectable_value(&mut self.mode, Mode::Encrypt, "🔒 Шифрование");
            ui.selectable_value(&mut self.mode, Mode::Decrypt, "🔓 Дешифрование");
        });

        ui.add_space(8.0);
        self.draw_password_section(ui);
        ui.add_space(8.0);

        let input_label = match self.mode {
            Mode::Encrypt => "📝 Исходный текст:",
            Mode::Decrypt => "📝 Зашифрованный текст (Base64):",
        };
        ui.label(input_label);
        egui::ScrollArea::vertical()
            .id_salt("input_scroll")
            .max_height(120.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.input_text)
                        .desired_width(f32::INFINITY)
                        .desired_rows(5)
                        .hint_text("Введите текст..."),
                );
            });

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            let btn_text = match self.mode {
                Mode::Encrypt => "🔒 Зашифровать",
                Mode::Decrypt => "🔓 Расшифровать",
            };

            if ui
                .add_sized([150.0, 35.0], egui::Button::new(btn_text))
                .clicked()
            {
                match self.mode {
                    Mode::Encrypt => self.encrypt_string(),
                    Mode::Decrypt => self.decrypt_string(),
                }
            }

            if ui
                .add_sized([100.0, 35.0], egui::Button::new("🔄 Очистить"))
                .clicked()
            {
                self.input_text.clear();
                self.output_text.clear();
                self.status = Status::None;
            }

            if !self.output_text.is_empty() {
                if ui
                    .add_sized([100.0, 35.0], egui::Button::new("📋 Копировать"))
                    .clicked()
                {
                    ui.output_mut(|o| o.copied_text = self.output_text.clone());
                    self.status = Status::Success("Скопировано в буфер обмена!".into());
                }

                if ui
                    .add_sized([80.0, 35.0], egui::Button::new("↕ Swap"))
                    .on_hover_text("Переместить результат во ввод")
                    .clicked()
                {
                    self.input_text = self.output_text.clone();
                    self.output_text.clear();
                    self.mode = match self.mode {
                        Mode::Encrypt => Mode::Decrypt,
                        Mode::Decrypt => Mode::Encrypt,
                    };
                }
            }
        });

        ui.add_space(8.0);

        if !self.output_text.is_empty() {
            ui.label("📤 Результат:");
            let mut output_display = self.output_text.clone();
            egui::ScrollArea::vertical()
                .id_salt("output_scroll")
                .max_height(120.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut output_display)
                            .desired_width(f32::INFINITY)
                            .desired_rows(5)
                            .interactive(false),
                    );
                });
        }

        self.draw_status(ui);
    }

    fn draw_files_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Режим:");
            let old_mode = self.mode;
            ui.selectable_value(&mut self.mode, Mode::Encrypt, "🔒 Шифрование");
            ui.selectable_value(&mut self.mode, Mode::Decrypt, "🔓 Дешифрование");
            if old_mode != self.mode && !self.input_file_path.is_empty() {
                self.output_file_path = file_ops::default_output(
                    &self.input_file_path,
                    self.mode == Mode::Encrypt,
                );
            }
        });

        ui.add_space(8.0);
        self.draw_password_section(ui);
        ui.add_space(12.0);

        ui.label("📂 Входной файл:");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.input_file_path)
                    .desired_width(ui.available_width() - 110.0)
                    .hint_text("Путь к файлу..."),
            );
            if ui.button("📁 Обзор").clicked() {
                self.pick_input_file();
            }
        });

        ui.add_space(8.0);

        ui.label("💾 Выходной файл:");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.output_file_path)
                    .desired_width(ui.available_width() - 110.0)
                    .hint_text("Путь сохранения..."),
            );
            if ui.button("📁 Обзор").clicked() {
                self.pick_output_file();
            }
        });

        ui.add_space(16.0);

        ui.horizontal(|ui| {
            let btn_text = match self.mode {
                Mode::Encrypt => "🔒 Зашифровать файл",
                Mode::Decrypt => "🔓 Расшифровать файл",
            };

            let button = ui.add_sized(
                [200.0, 40.0],
                egui::Button::new(if self.is_processing {
                    "⏳ Обработка..."
                } else {
                    btn_text
                }),
            );

            if button.clicked() && !self.is_processing {
                self.process_file();
            }

            if ui
                .add_sized([100.0, 40.0], egui::Button::new("🔄 Сброс"))
                .clicked()
            {
                self.input_file_path.clear();
                self.output_file_path.clear();
                self.status = Status::None;
            }
        });

        self.draw_status(ui);

        ui.add_space(20.0);
        ui.separator();

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(40, 40, 60))
            .rounding(6.0)
            .inner_margin(10.0)
            .show(ui, |ui: &mut egui::Ui| {
                ui.label("💡 Подсказка:");
                ui.label("• Зашифрованные файлы сохраняются с расширением .enc");
                ui.label("• При дешифровании расширение .enc автоматически убирается");
                ui.label("• Можно шифровать любые файлы: документы, фото, архивы");
            });
    }
}

impl eframe::App for CryptoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("🔐 Crypto Porhun Tool");
                ui.label("AES-256-GCM + Argon2 шифрование");
            });

            ui.add_space(8.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Strings, "📝 Строки");
                ui.selectable_value(&mut self.tab, Tab::Files, "📂 Файлы");
            });

            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.tab {
                    Tab::Strings => self.draw_strings_tab(ui),
                    Tab::Files => self.draw_files_tab(ui),
                }
            });
        });
    }
}