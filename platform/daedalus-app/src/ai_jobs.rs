//! Runs the AI Assistant's requests (`Command::AiRun`) off the UI thread:
//! one answer at a time, streamed back as `AiAction::Chunk`, cancelled by
//! killing its curl process. `daedalus_ai::runtime::Client` refuses when AI
//! is off or the endpoint is not local, so nothing starts then.

use std::sync::mpsc::Sender;

use daedalus_ai::runtime::{Cancel, Client, CurlTransport};
use daedalus_core::Command;
use daedalus_core::ai_state::{AiAction, AiEffect};

#[derive(Default)]
pub struct AiJobs {
    /// The answer being streamed and its cancel handle.
    current: Option<(u64, Cancel)>,
}

impl AiJobs {
    pub fn handle(&mut self, effect: AiEffect, tx: &Sender<Command>, ctx: &egui::Context) {
        match effect {
            AiEffect::Start {
                id,
                config,
                messages,
            } => {
                self.cancel();
                let cancel = Cancel::new();
                self.current = Some((id, cancel.clone()));
                let tx = tx.clone();
                let ctx = ctx.clone();
                let send = move |a: AiAction| {
                    let _ = tx.send(Command::Ai(a));
                    ctx.request_repaint();
                };
                let started = std::thread::Builder::new()
                    .name("daedalus-ai".into())
                    .spawn({
                        let send = send.clone();
                        move || {
                            let result = Client::new(&config, &CurlTransport).and_then(|c| {
                                c.chat(&messages, &cancel, &mut |text| {
                                    send(AiAction::Chunk {
                                        id,
                                        text: text.to_owned(),
                                    })
                                })
                            });
                            send(AiAction::Finished {
                                id,
                                result: result.map(|o| o.model).map_err(|e| e.to_string()),
                            });
                        }
                    });
                if let Err(e) = started {
                    send(AiAction::Finished {
                        id,
                        result: Err(format!("Cannot start the AI thread: {e}")),
                    });
                }
            }
            AiEffect::Cancel(id) => {
                if self.current.as_ref().is_some_and(|(c, _)| *c == id) {
                    self.cancel();
                }
            }
            AiEffect::ListModels(config) => {
                let tx = tx.clone();
                let ctx = ctx.clone();
                let _ = std::thread::Builder::new()
                    .name("daedalus-ai-models".into())
                    .spawn(move || {
                        let r = Client::new(&config, &CurlTransport)
                            .and_then(|c| c.list_models(&Cancel::new()))
                            .map_err(|e| e.to_string());
                        let _ = tx.send(Command::Ai(AiAction::Tested(r)));
                        ctx.request_repaint();
                    });
            }
        }
    }

    pub fn cancel(&mut self) {
        if let Some((_, c)) = self.current.take() {
            c.cancel();
        }
    }
}

impl Drop for AiJobs {
    fn drop(&mut self) {
        self.cancel();
    }
}
