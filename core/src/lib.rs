use reqwest::Client;
use serde_derive::{Deserialize, Serialize};
use std::sync::mpsc::TryRecvError;
use std::sync::mpsc::{Receiver, Sender};
use tokio::runtime::Runtime;

#[derive(Deserialize, Serialize)]
struct HttpbinJson {
    json: Body,
}

#[derive(Deserialize, Serialize)]
struct Body {
    incr: u32,
}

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
        self.rt.spawn(async move {
            // Send a request with an increment value.
            let body: HttpbinJson = Client::default()
                .post("https://httpbin.org/anything")
                .json(&Body { incr })
                .send()
                .await
                .expect("Unable to send request")
                .json()
                .await
                .expect("Unable to parse response");

            // After parsing the response, notify the Gui thread of the increment value.
            let _ = tx.send(body.json.incr);
        });
    }

    pub fn try_get(&self) -> Result<u32, TryRecvError> {
        self.rx.try_recv()
    }
}
