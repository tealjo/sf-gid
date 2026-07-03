use crossterm::event::{self, Event, KeyEvent};
use std::time::Duration;
use tokio::sync::mpsc;

pub enum AppEvent {
    Key(KeyEvent),
    Tick,
    Resize,
}

pub struct EventHandler {
    rx: mpsc::UnboundedReceiver<AppEvent>,
}

impl EventHandler {
    pub fn new(tick_rate_ms: u64) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            loop {
                let tick = Duration::from_millis(tick_rate_ms);

                // crossterm's event polling is blocking, so run it on a blocking thread
                let event_available =
                    tokio::task::spawn_blocking(move || event::poll(tick).unwrap_or(false))
                        .await
                        .unwrap_or(false);

                if event_available {
                    match event::read() {
                        Ok(Event::Key(key)) => {
                            let _ = tx.send(AppEvent::Key(key));
                        }
                        Ok(Event::Resize(..)) => {
                            let _ = tx.send(AppEvent::Resize);
                        }
                        _ => {}
                    }
                } else {
                    let _ = tx.send(AppEvent::Tick);
                }
            }
        });

        Self { rx }
    }

    pub async fn next(&mut self) -> AppEvent {
        self.rx.recv().await.unwrap_or(AppEvent::Tick)
    }
}
