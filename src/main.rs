// #![allow(unused_imports)]
// #![allow(unused_variables)]
// #![allow(dead_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release, doesnt really work

use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::sync::mpsc::TryRecvError;
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self};

use arboard::Clipboard;
use dirs;
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native("prte", options, Box::new(|_cc| Ok(Box::<App>::default())))
}

struct App {
    link: String,
    is_mp3: bool,
    playlist: bool,
    show_info: bool,
    pressed_enter: bool,
    try_thumbnail: bool,
    path: PathBuf,
    sender: Sender<i32>,
    receiver: Receiver<i32>,
    status_msg: String,
    clipboard: Clipboard
}

struct Config {
    link: String,
    is_mp3: bool,
    playlist: bool,
    try_thumbnail: bool,
    path: PathBuf,
}

impl Config {
    fn new() -> Self {
        Config {
            link: String::new(),
            is_mp3: true,
            playlist: false,
            path: PathBuf::new(),
            try_thumbnail: false,
        }
    }
}

impl Default for App {
    fn default() -> Self {
        let (sender, receiver) = channel();

        let clipboard = Clipboard::new().expect("ERROR: system clipboard not found");

        let path = match dirs::audio_dir() {
            Some(path) => path,
            None => {
                eprintln!("WARNING: music directory not found, using home directory");
                dirs::home_dir().expect("ERROR: home directory not found")
            }
        };

        Self {
            link: String::new(),
            is_mp3: true,
            playlist: false,
            show_info: false,
            pressed_enter: false,
            try_thumbnail: false,
            path,
            status_msg: String::new(),
            sender,
            receiver,
            clipboard,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("PRTE v0.4");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let name_label = ui.label("link: ");
                let input_line = ui
                    .text_edit_singleline(&mut self.link) // paste text here
                    .labelled_by(name_label.id);
                self.pressed_enter =
                    input_line.lost_focus() && ui.input(|x| x.key_pressed(egui::Key::Enter));
                input_line.context_menu(|ui| {
                    if ui.button("Paste").clicked() {
                        if let Ok(clipboard_text) = self.clipboard.get_text() {
                            self.link = clipboard_text.clone();
                        }
                        ui.close();
                    }
                })
            });

            ui.add_space(10.0);

            let mut config = Config::new();

            ui.checkbox(&mut self.is_mp3, "only audio");
            ui.checkbox(&mut self.playlist, "playlist");
            ui.checkbox(&mut self.try_thumbnail, "embed thumbnail");

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.add_space(ui.available_width() / 2.0 - 40.0);

                if ui.button("download").clicked() || self.pressed_enter {
                    self.status_msg = "downloading...".to_string();
                    self.show_info = true;

                    config.link = self.link.clone();
                    config.is_mp3 = self.is_mp3;
                    config.playlist = self.playlist;
                    config.path = self.path.clone();
                    config.try_thumbnail = self.try_thumbnail.clone();

                    download(config, self.sender.clone(), ui.ctx().clone());
                }
            });

            if self.show_info {
                let received = self.receiver.try_recv();
                // dbg!(&received);
                match received {
                    Ok(0) => {
                        self.status_msg = "done!".into();
                        self.show_info = false;
                    }
                    Ok(code) => {
                        self.status_msg =
                            format!("ERROR: download may have failed! exit code: {}", code);
                        self.show_info = false;
                    }
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        self.status_msg = "ERROR: worker disconnected".into();
                        self.show_info = false;
                    }
                }
            }
            ui.add_space(10.0);
            ui.label(&self.status_msg);
        });
    }
}

fn download(config: Config, sender: Sender<i32>, ctx: egui::Context) {
    thread::spawn(move || {
        let mut yt_dlp = Command::new("yt-dlp");

        yt_dlp
            .arg(config.link)
            .arg("--path")
            .arg(config.path)
            .arg("--windows-filenames");

        // simulate
        // yt_dlp.arg("-s");

        // verbose output
        // yt_dlp.arg("-v");

        if config.is_mp3 {
            // extract audio needs ffmpeg installed
            yt_dlp.arg("-x");
            yt_dlp.arg("--audio-format");
            yt_dlp.arg("mp3");
        } else {
            yt_dlp.arg("-t");
            yt_dlp.arg("mp4");
        }
 
        if config.try_thumbnail {
            yt_dlp.arg("--embed-thumbnail");
            yt_dlp.arg("--embed-metadata");
        }

        if !config.playlist {
            yt_dlp.arg("--no-playlist");
        }
        // run the actual command
        let status = yt_dlp.status().expect("ERROR: can't find yt-dlp executable");

        let code = status.code().unwrap_or(-1);
        sender.send(code).ok();

        ctx.request_repaint();
    });
}
