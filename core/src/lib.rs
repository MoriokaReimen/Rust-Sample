use std::sync::mpsc::TryRecvError;
use std::sync::mpsc::{Receiver, Sender};
use tokio::runtime::Runtime;
use tracing::info;

pub struct Core {
    // Sender/Receiver for async notifications.
    tx: Sender<u32>,
    rx: Receiver<u32>,
    rt: Runtime,
}

impl Core {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = std::sync::mpsc::channel();
        Ok(Core {
            tx,
            rx,
            rt: Runtime::new()?,
        })
    }

    pub fn send_req(&self, incr: u32) {
        let tx = self.tx.clone();
        let ret = self.rt.spawn(async move {
            driver::send_req(incr, tx).await;
        });
        info!("{:?}", ret);
    }

    pub fn try_get(&self) -> Result<u32, TryRecvError> {
        self.rx.try_recv()
    }
}
