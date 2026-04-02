use crate::app::VpnApp;
use crate::state_manager::StateManager;
use openaws_vpn_client::cmd::{connect_ovpn, ProcessInfo};
use openaws_vpn_client::logger::Logger;
use openaws_vpn_client::saml_server::{start_saml_receiver, Saml};
use openaws_vpn_client::task::{OavcProcessTask, OavcTask};
use std::rc::Rc;
use std::sync::Arc;

pub struct SamlServer {}

impl SamlServer {
    pub fn new() -> SamlServer {
        SamlServer {}
    }

    pub fn start_server(&self, app: Rc<VpnApp>) {
        app.log.append("Starting SAML server at 0.0.0.0:35001...");

        println!("Starting server");

        let pwd = app.config.pwd.clone();
        let runtime = app.runtime.clone();

        let rx = start_saml_receiver(&runtime, pwd);

        let log = app.log.clone();
        let handle = runtime.spawn(async {});
        let join = OavcTask {
            name: "SAML Server".to_string(),
            handle,
            log,
        };

        app.server.replace(Some(join));
        let log = app.log.clone();
        let addr = app.config.addresses.clone();
        let port = app.config.remote.clone();
        let config = app.config.config.clone();
        let st = app.openvpn_connection.clone();
        let stager = app.state.clone();
        let manager = app.connection_manager.clone();

        std::thread::spawn(move || loop {
            let data = rx.recv().unwrap();
            {
                log.append(format!("SAML Data: {:?}...", &data.data[..6]).as_str());
            }

            let addr = {
                let addr = addr.clone();
                let addr = addr.lock().unwrap();
                addr.as_ref().unwrap()[0].to_string()
            };
            let config = {
                let config = config.clone();
                let config = config.lock().unwrap();
                config.as_ref().unwrap().clone()
            };
            let port = {
                let port = port.clone();
                let port = port.lock().unwrap();
                port.as_ref().unwrap().clone().1
            };

            let info = Arc::new(ProcessInfo::new());

            let handle = {
                let info = info.clone();
                let log = log.clone();
                let manager = manager.clone();
                runtime.clone().spawn(async move {
                    let con = connect_ovpn(log.clone(), config, addr, port, data, info, false).await;
                    let man = manager.lock().unwrap();
                    man.as_ref().unwrap().try_disconnect();
                    con
                })
            };

            let task =
                OavcProcessTask::new("OpenVPN Connection".to_string(), handle, log.clone(), info);
            {
                let mut st = st.lock().unwrap();
                *st = Some(task);
            }

            let state_manager = stager.clone();
            StateManager::change_state(move || {
                let stager = state_manager.lock().unwrap();
                stager.as_ref().unwrap().set_connected();
            });
        });
    }
}
