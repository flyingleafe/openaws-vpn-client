use crate::config::Pwd;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::mpsc::SyncSender;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::Mutex;
use warp::http::StatusCode;
use warp::reply::WithStatus;
use warp::{Filter, Rejection};

/// Starts a SAML receiver server on 0.0.0.0:35001.
/// Returns a Receiver that yields Saml data when the browser POSTs the SAML response.
pub fn start_saml_receiver(
    runtime: &Arc<Runtime>,
    pwd: Arc<Mutex<Option<Pwd>>>,
) -> std::sync::mpsc::Receiver<Saml> {
    let (tx, rx) = std::sync::mpsc::sync_channel::<Saml>(1);

    let sender = warp::any().map(move || tx.clone());
    let pwd = warp::any().map(move || pwd.clone());

    let saml = warp::post()
        .and(warp::body::form())
        .and(sender)
        .and(pwd)
        .and_then(
            move |data: HashMap<String, String>,
                  sender: SyncSender<Saml>,
                  pwd: Arc<Mutex<Option<Pwd>>>| {
                async move {
                    let pwd = pwd.lock().await;
                    let saml = Saml {
                        data: data["SAMLResponse"].clone(),
                        pwd: pwd.deref().as_ref().unwrap().pwd.clone(),
                    };
                    sender.send(saml).unwrap();
                    println!("Got SAML data!");

                    Result::<WithStatus<_>, Rejection>::Ok(warp::reply::with_status(
                        "Got SAMLResponse field, it is now safe to close this window",
                        StatusCode::OK,
                    ))
                }
            },
        );

    runtime.spawn(warp::serve(saml).run(([0, 0, 0, 0], 35001)));

    rx
}

#[derive(Debug, Clone)]
pub struct Saml {
    pub data: String,
    pub pwd: String,
}

unsafe impl Send for Saml {}
unsafe impl Sync for Saml {}
