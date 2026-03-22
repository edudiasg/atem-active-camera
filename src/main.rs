use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use atem_rs::client::AtemClient;
use atem_rs::protocol::state::AtemState;
use eframe::egui;
use egui::{Color32, RichText};

const ATEM_IP: &str = "192.168.0.1"; // ATEM IP address

fn main() -> Result<()> {
    // Channel to receive the PROGRAM input from the background thread
    let (tx, rx) = mpsc::channel::<u16>();

    // Background thread to communicate with the ATEM
    thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
        rt.block_on(async move {
            if let Err(e) = atem_loop(tx).await {
                eprintln!("Error in ATEM loop: {e:?}");
            }
        });
    });

    // Window configuration
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(400.0, 300.0)),
        ..Default::default()
    };

    eframe::run_native(
        "ATEM Camera Monitor",
        options,
        Box::new(move |_cc| {
            Box::new(AtemApp {
                program_input: None,
                rx,
                inputs_to_show: vec![1, 2, 3, 4, 5, 6, 7, 8],
            })
        }),
    )?;

    Ok(())
}

struct AtemApp {
    program_input: Option<u16>,
    rx: mpsc::Receiver<u16>,
    inputs_to_show: Vec<u16>,
}

impl eframe::App for AtemApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Try to read the latest value from the channel (non-blocking)
        while let Ok(value) = self.rx.try_recv() {
            self.program_input = Some(value);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ATEM Camera Monitor");
            ui.separator();

            let program_text = match self.program_input {
                Some(v) => format!("PROGRAM input: {}", v),
                None => "Reading ATEM state...".to_string(),
            };
            ui.label(program_text);
            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                for input in &self.inputs_to_show {
                    let is_active = self.program_input == Some(*input);
                    let text = format!("Camera {}", input);

                    let color = if is_active {
                        Color32::GREEN
                    } else {
                        Color32::LIGHT_GRAY
                    };

                    let button = egui::Button::new(
                        RichText::new(text).color(Color32::BLACK),
                    )
                    .fill(color)
                    .min_size(egui::vec2(100.0, 40.0));

                    ui.add(button);
                }
            });
        });

        // Request periodic repaint so the UI stays responsive
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

async fn atem_loop(tx: mpsc::Sender<u16>) -> Result<()> {
    println!("Connecting to ATEM at {}...", ATEM_IP);
    let mut client = AtemClient::connect((ATEM_IP, 9910)).await?;
    println!("Connected to ATEM.");

    loop {
        let state: AtemState = client.state().clone();

        let program_input = state
            .video
            .mix_effects
            .get(&0) // M/E 1
            .and_then(|me| me.program_input)
            .unwrap_or(0);

        // Ignore error if receiver is gone
        let _ = tx.send(program_input as u16);

        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}