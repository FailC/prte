#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]
// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

extern crate dirs;

use std::process::{Command, ExitStatus};
use std::path::PathBuf;
use std::thread::{self, JoinHandle};
use std::sync::mpsc::{Receiver, channel};
use std::sync::mpsc::Sender;
use std::sync::mpsc::TryRecvError;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "prte",
        options,
        Box::new(|cc| {
            Ok(Box::<App>::default())
        }),
    )
}

struct App {
    link: String,
    is_mp3: bool,
    no_playlist: bool,
    show_info: bool,
    info_text: String,
    path: PathBuf,
    sender: Sender<i32>,
    receiver: Receiver<i32>,
    status_msg: String,
    number: i32,
}

struct Config {
    link: String,
    is_mp3: bool,
    no_playlist: bool,
    path: PathBuf,
}

impl Config {
    fn new() -> Self {
        Config {link: String::new(), is_mp3: true, no_playlist: false, path: PathBuf::new()}
    }
}

impl Default for App {
    fn default() -> Self {
        let (sender, receiver) = channel();
        let path = dirs::audio_dir().expect("can't find music folder");
        Self {
            link: String::new(),
            is_mp3: true,
            no_playlist: false,
            show_info: false,
            info_text: String::new(),
            path: PathBuf::new(),
            status_msg: String::new(),
            sender,
            receiver,
            number: 0,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("PRTE v0.3");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let name_label = ui.label("link: ");
                ui.text_edit_singleline(&mut self.link)
                    .labelled_by(name_label.id);
            });

            ui.add_space(10.0);
            // ui.separator();

            let mut config = Config::new();

            ui.checkbox(&mut self.is_mp3, "only audio");
            ui.checkbox(&mut self.no_playlist, "playlist");

            // ui.separator();

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.add_space(ui.available_width() / 2.0 - 40.0);

                if ui.button("download").clicked() {
                    self.status_msg = "waiting".to_string();
                    self.show_info = true;

                    config.link = self.link.clone();
                    config.is_mp3 = self.is_mp3;
                    config.no_playlist = self.no_playlist;
                    config.path = self.path.clone();

                    download(config, self.sender.clone(), ui.ctx().clone());
                }
            });


            if self.show_info {
                self.status_msg = "downloading...".to_string();
                let received = self.receiver.try_recv();
                // dbg!(&received);
                match received {
                    Ok(0) => {
                        self.status_msg = "done!".into();
                        self.show_info = false;
                    }
                    Ok(code) => {
                        self.status_msg = format!("ERROR: download failed! exit code: {}", code);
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

    let handler = thread::spawn(move  || {
        let mut yt_dlp = Command::new("yt-dlp");

        yt_dlp.arg(config.link)
              .arg("--path")
              .arg(config.path)
              .arg("--windows-filenames");

        // simulate
        yt_dlp.arg("-s");

        // qiuet mode
        // yt_dlp.arg("-q");

        if config.is_mp3 {
            // extract audio needs ffmpeg installed
            yt_dlp.arg("-x");
            // yt_dlp.arg("--audio-format");
            // yt_dlp.arg("mp3");
            yt_dlp.arg("-t");
            yt_dlp.arg("mp3");
            yt_dlp.arg("--audio-quality");
            yt_dlp.arg("0");
        }
        else {
            yt_dlp.arg("-t");
            yt_dlp.arg("mp4");
        }
        if config.no_playlist {
            yt_dlp.arg("--no-playlist");
        }
        // run the actual command
        let status = yt_dlp.status().expect("can't find yt-dlp executable");

        let code = status.code().unwrap_or(-1);
        sender.send(code).ok();

        // debug
        // eprintln!("yt-dlp finished");
        // if let Ok(sender) = sender.send(status) {
        //     println!("success sending");
        // }
        // else {
        //     eprintln!("sending failed");
        // }
        ctx.request_repaint();
    });
}


