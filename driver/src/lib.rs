use reqwest::Client;
use serde_derive::{Deserialize, Serialize};
use std::sync::mpsc::Sender;
use tracing::info;

#[derive(Deserialize, Serialize)]
struct HttpbinJson {
    json: Body,
}

#[derive(Deserialize, Serialize)]
struct Body {
    incr: u32,
}

pub async fn send_req(incr: u32, tx: Sender<u32>) {
    info!("Send Request");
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
    info!("Receive Response");
    let _ = tx.send(body.json.incr);
}
